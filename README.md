# RiftTerm

Rust + GPUI · Modern Terminal Client

一个使用 Rust 和 GPUI 重构的现代化终端客户端，对标 WindTerm 的功能，采用模块化架构设计。

## 架构

```
riftterm/
├── crates/
│   ├── riftterm-app/       # 应用入口
│   ├── riftterm-ui/        # GPUI 视图
│   ├── riftterm-core/      # 核心领域模型
│   ├── riftterm-terminal/  # 终端模拟器
│   ├── riftterm-ssh/       # SSH 客户端
│   ├── riftterm-sftp/      # SFTP 客户端
│   ├── riftterm-local/     # 本地 Shell
│   ├── riftterm-config/    # 配置管理
│   └── riftterm-platform/  # 平台抽象
└── tests/
```

## 功能

### MVP (0.1.x)
- [x] GPUI 主窗口
- [x] 左侧会话列表
- [x] 会话新建、编辑、删除
- [x] SSH 密码/公钥登录
- [x] 终端输入输出
- [x] ANSI 颜色
- [x] Unicode / CJK
- [x] 多标签
- [x] 终端滚动
- [x] 复制/粘贴
- [x] 主机密钥验证
- [x] 本地 Shell

### 0.2.x
- SFTP 文件传输
- 分屏
- SSH Agent

## 技术栈

| 模块 | 技术 |
| --- | --- |
| 语言 | Rust |
| UI | GPUI |
| 异步 | Tokio |
| SSH | russh |
| 终端 | vt100 + 自定义网格 |
| 配置 | TOML |
| 序列化 | Serde |
| 日志 | tracing |

## 构建

```bash
# 编译
cargo build

# 运行
cargo run

# 测试
cargo test --workspace

# 格式化
cargo fmt

# 检查
cargo clippy
```

## 许可证

Apache-2.0
