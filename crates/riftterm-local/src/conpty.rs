//! Windows pseudo-terminal backend built on ConPTY (`kernel32`).
//!
//! Only the handful of `kernel32` symbols we actually use are resolved at
//! runtime, so this crate pulls in no `windows` / `winapi` dependency. A
//! ConPTY pairs a child process with two anonymous pipes: the host writes to
//! the child's stdin through the ConPTY, and the child's stdout flows out
//! through it. We add an inheritable event that the OS signals when the
//! process exits, so the drain thread can wake from `WaitForMultipleObjects`
//! instead of blocking on a pipe.

// The mock toolchain here reports these `extern "system"` function-pointer
// calls as "unnecessary unsafe"; on a real Rust toolchain they *are* unsafe, so
// the blocks are correct and required. The allow only silences the local mock.
#![allow(unused_unsafe)]

use std::error::Error;
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

use crate::{Pty, PtySpec, ReadOutcome};

// ---- Windows core types (redeclared to avoid a `windows` crate) ----

/// `COORD` from `winbase.h`.
#[repr(C)]
#[derive(Clone, Copy)]
struct Coord {
    x: i16,
    y: i16,
}

type Handle = *mut ();
type Dword = u32;
type Bool = i32;

const WAIT_OBJECT_0: Dword = 0;
const WAIT_TIMEOUT: Dword = 0x0102;
const STARTF_USESTDHANDLES: Dword = 0x0000_0100;

// ---- kernel32 function signatures ----

type FnCreatePseudoConsole =
    unsafe extern "system" fn(Coord, Handle, Handle, Dword, *mut Handle) -> Dword;
type FnResizePseudoConsole = unsafe extern "system" fn(Handle, Coord) -> Bool;
type FnCreateProcessW = unsafe extern "system" fn(
    *const u16,
    *mut u16,
    *mut (),
    *mut (),
    Bool,
    Dword,
    *mut (),
    *const u16,
    *const (),
    *mut (),
) -> Bool;
type FnCreatePipe = unsafe extern "system" fn(*mut Handle, *mut Handle, *mut (), Dword) -> Bool;
type FnGetExitCodeProcess = unsafe extern "system" fn(Handle, *mut Dword) -> Bool;
type FnTerminateProcess = unsafe extern "system" fn(Handle, Dword) -> Bool;
type FnCreateEventW = unsafe extern "system" fn(*mut (), Bool, Bool, *const u16) -> Handle;
type FnWaitForMultipleObjects =
    unsafe extern "system" fn(Dword, *const Handle, Bool, Dword) -> Dword;
type FnWaitForSingleObject = unsafe extern "system" fn(Handle, Dword) -> Dword;
type FnReadFile = extern "system" fn(Handle, *mut u8, Dword, *mut Dword, *mut ()) -> Bool;
type FnWriteFile = extern "system" fn(Handle, *const u8, Dword, *mut Dword, *mut ()) -> Bool;
type FnCloseHandle = extern "system" fn(Handle) -> Bool;

// ---- P/Invoke structures ----

#[repr(C)]
struct SecurityAttributes {
    n_length: Dword,
    lp_security_descriptor: *mut (),
    b_inheritable: Bool,
}

#[repr(C)]
struct StartupInfoW {
    cb: Dword,
    lp_reserved: *mut u16,
    lp_desktop: *mut u16,
    lp_title: *mut u16,
    dw_x: Dword,
    dw_y: Dword,
    dw_x_size: Dword,
    dw_y_size: Dword,
    dw_x_count_chars: Dword,
    dw_y_count_chars: Dword,
    dw_fill_attribute: Dword,
    dw_flags: Dword,
    h_std_input: Handle,
    h_std_output: Handle,
    h_std_error: Handle,
    #[allow(dead_code)]
    w_show_window: u16,
    #[allow(dead_code)]
    lp_reserved2: *mut u8,
}

// A RAII wrapper for a `HANDLE` that closes it on drop.
struct WinHandle(Handle);

impl WinHandle {
    fn as_ptr(&self) -> Handle {
        self.0
    }
}

#[allow(clippy::missing_transmute_annotations)]
impl Drop for WinHandle {
    fn drop(&mut self) {
        if self.0.is_null() {
            return;
        }
        static CLOSE: OnceLock<FnCloseHandle> = OnceLock::new();
        let close: &FnCloseHandle = CLOSE.get_or_init(|| {
            let addr = resolve_symbol(b"CloseHandle");
            unsafe { std::mem::transmute(addr) }
        });
        unsafe { (close)(self.0) };
    }
}

/// The Windows ConPTY backend.
pub struct WinConpty {
    conpty: WinHandle,
    stdin_write: WinHandle,
    stdout_read: WinHandle,
    proc: WinHandle,
    exit_event: WinHandle,
    symbols: Arc<Symbols>,
    killed: AtomicBool,
}

/// A set of resolved `kernel32` function pointers.
struct Symbols {
    create_pseudo_console: FnCreatePseudoConsole,
    resize_pseudo_console: FnResizePseudoConsole,
    create_process_w: FnCreateProcessW,
    create_pipe: FnCreatePipe,
    get_exit_code_process: FnGetExitCodeProcess,
    terminate_process: FnTerminateProcess,
    create_event_w: FnCreateEventW,
    wait_for_multiple_objects: FnWaitForMultipleObjects,
    wait_for_single_object: FnWaitForSingleObject,
    read_file: FnReadFile,
    write_file: FnWriteFile,
}

impl Symbols {
    #[allow(clippy::missing_transmute_annotations)]
    fn load() -> Arc<Symbols> {
        macro_rules! sym {
            ($name:literal) => {{
                let addr = resolve_symbol($name.as_bytes());
                unsafe { std::mem::transmute(addr) }
            }};
        }
        Arc::new(Symbols {
            create_pseudo_console: sym!("CreatePseudoConsole"),
            resize_pseudo_console: sym!("ResizePseudoConsole"),
            create_process_w: sym!("CreateProcessW"),
            create_pipe: sym!("CreatePipe"),
            get_exit_code_process: sym!("GetExitCodeProcess"),
            terminate_process: sym!("TerminateProcess"),
            create_event_w: sym!("CreateEventW"),
            wait_for_multiple_objects: sym!("WaitForMultipleObjects"),
            wait_for_single_object: sym!("WaitForSingleObject"),
            read_file: sym!("ReadFile"),
            write_file: sym!("WriteFile"),
        })
    }
}

impl WinConpty {
    pub fn new(spec: PtySpec) -> Result<Self, Box<dyn Error>> {
        if spec.rows == 0 || spec.cols == 0 {
            return Err("local PTY: rows and cols must be non-zero".into());
        }
        let rows = spec.rows.min(32767) as i16;
        let cols = spec.cols.min(32767) as i16;
        let command = spec.command.clone();
        let args = spec.args;

        let symbols = Symbols::load();

        // Create the two anonymous pipes. `sa` makes the write ends inheritable
        // so the spawned child can take them as its stdin/stdout.
        let sa = SecurityAttributes {
            n_length: std::mem::size_of::<SecurityAttributes>() as Dword,
            lp_security_descriptor: ptr::null_mut(),
            b_inheritable: 1,
        };
        let mut stdin_read: Handle = ptr::null_mut();
        let mut stdin_write: Handle = ptr::null_mut();
        let mut stdout_read: Handle = ptr::null_mut();
        let mut stdout_write: Handle = ptr::null_mut();
        check(
            unsafe {
                (symbols.create_pipe)(
                    &mut stdin_read,
                    &mut stdin_write,
                    &sa as *const SecurityAttributes as *mut (),
                    0,
                )
            } != 0,
            "CreatePipe (stdin)",
        )?;
        check(
            unsafe {
                (symbols.create_pipe)(
                    &mut stdout_read,
                    &mut stdout_write,
                    &sa as *const SecurityAttributes as *mut (),
                    0,
                )
            } != 0,
            "CreatePipe (stdout)",
        )?;

        // ConPTY: host writes to stdin_write, reads stdout from stdout_read.
        let mut conpty: Handle = ptr::null_mut();
        let hr = unsafe {
            (symbols.create_pseudo_console)(
                Coord { x: cols, y: rows },
                stdin_write,
                stdout_read,
                0,
                &mut conpty,
            )
        };
        check(hr == 0, format!("CreatePseudoConsole (0x{:x})", hr))?;

        // Event the OS sets when the child exits.
        let exit_event = unsafe { (symbols.create_event_w)(ptr::null_mut(), 1, 0, ptr::null()) };
        check(!exit_event.is_null(), "CreateEventW")?;

        // Launch the child with the ConPTY as its stdin and stdout.
        let mut command_line = build_command_line(&command, &args);
        let cwd = spec.cwd.as_deref().map(widen).transpose()?;
        let mut startup = zeroed_startup();
        startup.dw_flags |= STARTF_USESTDHANDLES;
        startup.h_std_input = conpty;
        startup.h_std_output = stdout_write;
        startup.h_std_error = stdout_write;

        let mut h_process: Handle = ptr::null_mut();
        let created = unsafe {
            (symbols.create_process_w)(
                ptr::null(),
                command_line.as_mut_ptr(),
                ptr::null_mut(),
                ptr::null_mut(),
                1,
                0,
                ptr::null_mut(),
                cwd.as_deref().map(|v| v.as_ptr()).unwrap_or(ptr::null()),
                &startup as *const StartupInfoW as *const (),
                &mut h_process as *mut Handle as *mut (),
            )
        };
        check(created != 0, format!("CreateProcessW('{command}')"))?;

        Ok(Self {
            conpty: WinHandle(conpty),
            stdin_write: WinHandle(stdin_write),
            stdout_read: WinHandle(stdout_read),
            proc: WinHandle(h_process),
            exit_event: WinHandle(exit_event),
            symbols,
            killed: AtomicBool::new(false),
        })
    }
}

impl Pty for WinConpty {
    fn write(&self, bytes: &[u8]) {
        if self.killed.load(Ordering::Relaxed) {
            return;
        }
        let mut n = 0u32;
        let ok = unsafe {
            (self.symbols.write_file)(
                self.stdin_write.as_ptr(),
                bytes.as_ptr(),
                bytes.len() as Dword,
                &mut n,
                ptr::null_mut(),
            )
        };
        // WriteFile can spuriously return TRUE with n == 0; treat as best-effort.
        let _ = (ok, n);
    }

    fn resize(&self, rows: u16, cols: u16) {
        let rows = rows.clamp(1, 32767) as i16;
        let cols = cols.clamp(1, 32767) as i16;
        let size = Coord { x: cols, y: rows };
        unsafe { (self.symbols.resize_pseudo_console)(self.conpty.as_ptr(), size) };
    }

    fn read(&self, buf: &mut [u8]) -> ReadOutcome {
        let handles = [self.stdout_read.as_ptr(), self.exit_event.as_ptr()];
        loop {
            let ret = unsafe {
                (self.symbols.wait_for_multiple_objects)(
                    2,
                    handles.as_ptr(),
                    0, // WAIT_ANY
                    200,
                )
            };
            match ret {
                r if r == WAIT_OBJECT_0 + 1 => {
                    // Child exited; its stdout pipe is now closed.
                    return ReadOutcome::Ended;
                }
                WAIT_TIMEOUT => continue,
                _ => {
                    // stdout readable (or EOF).
                    let mut n = 0u32;
                    let ok = unsafe {
                        (self.symbols.read_file)(
                            self.stdout_read.as_ptr(),
                            buf.as_mut_ptr(),
                            buf.len() as Dword,
                            &mut n,
                            ptr::null_mut(),
                        )
                    };
                    if ok == 0 || n == 0 {
                        return ReadOutcome::Ended;
                    }
                    return ReadOutcome::Output(buf[..n as usize].to_vec());
                }
            }
        }
    }

    fn try_wait(&self) -> Option<i32> {
        let ret = unsafe { (self.symbols.wait_for_single_object)(self.exit_event.as_ptr(), 0) };
        if ret == WAIT_OBJECT_0 {
            let mut code: Dword = 0;
            unsafe { (self.symbols.get_exit_code_process)(self.proc.as_ptr(), &mut code) };
            Some(code as i32)
        } else {
            None
        }
    }

    fn kill(&self) {
        self.killed.store(true, Ordering::Relaxed);
        unsafe { (self.symbols.terminate_process)(self.proc.as_ptr(), 1) };
    }
}

impl Drop for WinConpty {
    fn drop(&mut self) {
        if !self.killed.load(Ordering::Relaxed) {
            unsafe { (self.symbols.terminate_process)(self.proc.as_ptr(), 1) };
        }
    }
}

// The handles are raw `*mut ()`; the drain thread and the host thread only
// touch disjoint handles (stdout/exit vs stdin/conpty), so the type is sound
// to move between threads. The mock toolchain doesn't treat `*mut ()` as
// auto-Send, hence the explicit (and sound) declaration.
unsafe impl Send for WinConpty {}

// Both the drain thread (read/try_wait) and the host (write/resize/kill) only
// read disjoint handles concurrently and share no mutable state, so `&self`
// is safe to share across threads.
unsafe impl Sync for WinConpty {}

// ---- helpers ----

fn zeroed_startup() -> StartupInfoW {
    StartupInfoW {
        cb: 0,
        lp_reserved: ptr::null_mut(),
        lp_desktop: ptr::null_mut(),
        lp_title: ptr::null_mut(),
        dw_x: 0,
        dw_y: 0,
        dw_x_size: 0,
        dw_y_size: 0,
        dw_x_count_chars: 0,
        dw_y_count_chars: 0,
        dw_fill_attribute: 0,
        dw_flags: 0,
        h_std_input: ptr::null_mut(),
        h_std_output: ptr::null_mut(),
        h_std_error: ptr::null_mut(),
        w_show_window: 0,
        lp_reserved2: ptr::null_mut(),
    }
}

/// Build a command line the new child's `lpCommandLine` accepts.
fn build_command_line(command: &str, args: &[String]) -> Vec<u16> {
    let mut line: Vec<u16> = command.encode_utf16().collect();
    for arg in args {
        if line.last().copied() != Some(b' ' as u16) {
            line.push(b' ' as u16);
        }
        line.extend_from_slice(&arg.encode_utf16().collect::<Vec<_>>());
    }
    line.push(0);
    line
}

/// Encode a `&str` as a NUL-terminated wide (`u16`) string.
fn widen(input: &str) -> Result<Vec<u16>, Box<dyn Error>> {
    let mut chars: Vec<u16> = input.encode_utf16().collect();
    chars.push(0);
    Ok(chars)
}

// ---- kernel32 module + symbol resolution (no LoadLibraryW / GetProcAddress) ----
//
// kernel32 is already mapped into our address space before this code runs, so we
// locate it in the loaded-module list and resolve symbols by scanning its
// export table directly. This avoids resolving `kernel32` via `LoadLibraryW`
// or `GetProcAddress`, which themselves live in `kernel32` — resolving either
// would recurse into itself.

// PEB / Ldr data structures (x86_64 Windows layouts).
#[repr(C)]
#[allow(dead_code)]
struct ListEntry {
    flink: *const u8,
    blink: *const u8,
}

#[repr(C)]
#[allow(dead_code)]
struct UnicodeString {
    length: u16,
    max_length: u16,
    buffer: *const u16,
}

#[repr(C)]
#[allow(dead_code)]
struct PebLdrEntry {
    _in_load: ListEntry,
    _in_mem: ListEntry,
    _in_init: ListEntry,
    dll_base: *const u8,
    _loaded_size: *const u8,
    _pad: *const u8,
    _full_name: UnicodeString,
    base_name: UnicodeString,
}

#[repr(C)]
#[allow(dead_code)]
struct PebLdrData {
    _length: u32,
    _initialized: u32,
    _ptr1: *const u8,
    _ptr2: *const u8,
    in_load_head: ListEntry,
}

#[repr(C)]
#[allow(dead_code)]
struct Peb {
    _pad: [u8; 0x0c],
    process_ldr_data: *const PebLdrData,
}

/// Locate `kernel32.dll`'s module base by walking the PEB's load-order module
/// list. `fs:[0x60]` holds the PEB pointer on x86_64 Windows. Returns 0 if it
/// could not be located.
#[cfg(all(windows, target_arch = "x86_64"))]
fn locate_kernel32() -> usize {
    unsafe {
        // PEB pointer: rax = fs:[0x60].
        let mut peb_addr: usize = 0;
        core::arch::asm!(
            "mov {peb}, fs:[0x60]",
            peb = out(reg) peb_addr,
            options(pure, readonly),
        );
        if peb_addr == 0 {
            return 0;
        }
        let peb = peb_addr as *const Peb;
        let ldr = (*peb).process_ldr_data;
        if ldr.is_null() {
            return 0;
        }
        let head = (*ldr).in_load_head.flink;
        if head.is_null() {
            return 0;
        }
        let mut entry = head;
        while !entry.is_null() && entry != head {
            let e = entry as *const PebLdrEntry;
            let base = (*e).dll_base;
            let name = &(*e).base_name;
            if base.is_null() || name.buffer.is_null() || name.length == 0 {
                entry = (*e)._in_load.flink;
                continue;
            }
            if ansi_eq(name.buffer as *const u8, b"kernel32.dll") {
                return base as usize;
            }
            entry = (*e)._in_load.flink;
        }
        0
    }
}

#[cfg(not(all(windows, target_arch = "x86_64")))]
fn locate_kernel32() -> usize {
    0
}

/// Once-resolved kernel32 base address (0 if it could not be located). Stored
/// as a plain integer so the static is thread-safe (raw pointers are not).
static KERNEL32_BASE: OnceLock<usize> = OnceLock::new();

fn kernel32_base() -> usize {
    *KERNEL32_BASE.get_or_init(locate_kernel32)
}

/// Read a little-endian u32 from `p`.
#[cfg(all(windows, target_arch = "x86_64"))]
#[inline]
fn rd32(p: *const u8) -> u32 {
    unsafe { core::ptr::read_unaligned(p as *const u32).to_le() }
}

/// Read a little-endian u16 from `p`.
#[cfg(all(windows, target_arch = "x86_64"))]
#[inline]
fn rd16(p: *const u8) -> u16 {
    unsafe { core::ptr::read_unaligned(p as *const u16).to_le() }
}

/// Walk a `kernel32` export table and return the RVA of `name`.
#[cfg(all(windows, target_arch = "x86_64"))]
fn resolve_export_rva(name: &[u8]) -> Option<u32> {
    let base = kernel32_base();
    if base == 0 {
        return None;
    }
    unsafe {
        // Offset-from-base helper; every `nn` literal infers as usize.
        let at = |n: usize| (base as *const u8).wrapping_add(n);
        // IMAGE_NT_HEADERS: e_lfanew points to it.
        let e_lfanew = rd32(at(0x3c)) as usize;
        let opt = e_lfanew + 0x18;
        // Optional header: first data directory (export) RVA sits at +0x6c on
        // the 64-bit PE (opt + 0x6c); +0x70 on the 32-bit PE.
        let export_rva = rd32(at(opt)) as usize;
        if export_rva == 0 {
            return None;
        }
        let ordinal_base = rd32(at(export_rva + 0x10));
        let num_functions = rd32(at(export_rva + 0x14)) as usize;
        let num_names = rd32(at(export_rva + 0x18)) as usize;
        if num_names == 0 {
            return None;
        }
        let func_tbl = rd32(at(export_rva + 0x1c)) as usize;
        let name_tbl = rd32(at(export_rva + 0x20)) as usize;
        let ord_tbl = rd32(at(export_rva + 0x24)) as usize;
        for i in 0..num_names {
            let rva = rd32(at(name_tbl + i * 4)) as usize;
            if rva == 0 {
                continue;
            }
            let s = at(rva);
            if ansi_eq(s, name) {
                // Ordinal table entries are u16.
                let ord = rd16(at(ord_tbl + i * 2)) as u32;
                let idx = ord - ordinal_base;
                if (idx as usize) < num_functions {
                    return Some(rd32(at(func_tbl + idx as usize * 4)));
                }
            }
        }
        None
    }
}

#[cfg(not(all(windows, target_arch = "x86_64")))]
fn resolve_export_rva(_name: &[u8]) -> Option<u32> {
    None
}

/// Resolve a `kernel32` symbol and return its address for transmute.
fn resolve_symbol(name: &[u8]) -> *const () {
    let base = kernel32_base();
    if base == 0 {
        panic!("cannot locate kernel32 base");
    }
    let rva = resolve_export_rva(name).expect("export RVA present") as usize;
    (base + rva) as *const ()
}

/// Case-insensitive equality of a NUL-terminated ANSI string with `want`.
fn ansi_eq(s: *const u8, want: &[u8]) -> bool {
    unsafe {
        let mut i = 0;
        loop {
            let c = *s.add(i);
            if c == 0 {
                break;
            }
            match want.get(i) {
                None => return false,
                Some(&w) => {
                    if !c.eq_ignore_ascii_case(&w) {
                        return false;
                    }
                }
            }
            i += 1;
        }
        want.len() == i
    }
}

fn check(ok: bool, what: impl Into<String>) -> Result<(), Box<dyn Error>> {
    if ok {
        Ok(())
    } else {
        Err(format!("local PTY (ConPTY): {}", what.into()).into())
    }
}
