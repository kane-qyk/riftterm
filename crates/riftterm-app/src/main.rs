//! RiftTerm 入口点
//!
//! Rust + GPUI · Modern Terminal Client

fn main() {
    // 初始化日志
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("riftterm=info".parse().unwrap()),
        )
        .try_init();

    // 运行应用
    riftterm_app::run_app();
}
