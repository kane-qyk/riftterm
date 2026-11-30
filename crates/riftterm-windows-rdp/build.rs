fn main() {
    println!("cargo:rerun-if-changed=native");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    #[cfg(windows)]
    build();
    #[cfg(not(windows))]
    panic!("the system RDP type library requires a Windows build host");
}

#[cfg(windows)]
fn build() {
    use std::path::PathBuf;
    let target = std::env::var("TARGET").expect("Cargo target");
    assert!(target.ends_with("windows-msvc"), "RDP requires MSVC");
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo output directory"));
    println!("cargo:rerun-if-env-changed=VCToolsInstallDir");
    let compiler = cc::Build::new().cpp(true).get_compiler();
    assert!(
        compiler.is_like_msvc(),
        "RDP requires the MSVC C++ compiler"
    );
    // Cargo normally discovers Visual Studio without a developer shell. The
    // compiler lives under <tools>/bin/Host<host>/<target>/cl.exe.
    let mut tools = std::env::var_os("VCToolsInstallDir")
        .map(PathBuf::from)
        .or_else(|| compiler.path().ancestors().nth(4).map(PathBuf::from))
        .expect("locate the installed MSVC toolchain");

    // If atlmfc has no atls.lib, search for a sibling version that does.
    // The header may be present without the library if the atlmfc component
    // was only partially installed (head-only).
    let atlmfc = tools.join("atlmfc");
    let has_header = atlmfc.join("include/atlbase.h").is_file();
    let has_lib = || {
        let arch = if target.starts_with("aarch64") { "arm64" } else { "x64" };
        atlmfc.join("lib").join(arch).join("atls.lib").is_file()
    };
    if !has_header || !has_lib() {
        if let Some(parent) = tools.ancestors().nth(1) {
            if let Ok(entries) = std::fs::read_dir(parent) {
                for entry in entries {
                    if let Ok(e) = entry {
                        let path = e.path();
                        if path.is_dir()
                            && path.join("atlmfc/include/atlbase.h").is_file()
                            && path.join("atlmfc/lib/x64/atls.lib").is_file()
                        {
                            if let Some(name) = path.file_name() {
                                if name.to_string_lossy().starts_with("14.") {
                                    if !has_lib() {
                                        println!(
                                            "cargo:warning=atls.lib not in {}"
                                            , atlmfc.join("lib").join("x64").display()
                                        );
                                    }
                                    println!("cargo:warning=Using atlmfc from {}", path.display());
                                    tools = path;
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    let configure = || {
        let mut build = cc::Build::new();
        build
            .cpp(true)
            .include("native")
            .include(tools.join("atlmfc/include"))
            .include(&out)
            .out_dir(&out)
            .flag("/std:c++17")
            .flag("/EHsc")
            .flag("/permissive-")
            .flag("/utf-8")
            .define("UNICODE", None)
            .define("_UNICODE", None);
        build
    };
    configure()
        .file("native/import.cpp")
        .try_compile_intermediates()
        .expect("import the installed mstscax.dll type library");
    configure()
        .file("native/host.cpp")
        .compile("riftterm_windows_rdp");
    let arch = if target.starts_with("aarch64") {
        "arm64"
    } else {
        "x64"
    };
    let lib = tools.join("atlmfc/lib").join(arch);
    assert!(
        lib.join("atls.lib").is_file(),
        "install MSVC ATL for {arch}"
    );
    println!("cargo:rustc-link-search=native={}", lib.display());
    for library in ["atls", "ole32", "oleaut32", "user32", "uuid", "comctl32"] {
        println!("cargo:rustc-link-lib={library}");
    }
}
