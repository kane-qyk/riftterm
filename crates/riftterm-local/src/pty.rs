//! 本地 PTY 管理

use tokio::sync::mpsc;

/// 本地 PTY
pub struct LocalPTY {
    /// 子进程 PID
    pid: Option<u32>,
    /// 行数和列数
    rows: u16,
    cols: u16,
    /// 输入发送端 (用于发送终端输入到子进程)
    input_tx: Option<mpsc::Sender<Vec<u8>>>,
    /// 输出接收端 (用于接收子进程输出)
    output_rx: Option<mpsc::Receiver<Vec<u8>>>,
    /// 命令
    command: String,
    /// 工作目录
    cwd: Option<String>,
}

impl LocalPTY {
    pub fn new(rows: u16, cols: u16) -> Self {
        Self {
            pid: None,
            rows,
            cols,
            input_tx: None,
            output_rx: None,
            command: String::new(),
            cwd: None,
        }
    }

    /// 启动本地 PTY (使用 tokio process 模拟 PTY)
    pub async fn spawn(&mut self, command: &str, cwd: Option<String>) -> Result<u32, anyhow::Error> {
        let cwd = cwd.unwrap_or_else(|| {
            std::env::current_dir()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default()
        });

        // 启动子进程
        let child_pid = Self::spawn_process(command, &cwd)?;
        self.pid = Some(child_pid);

        // 创建输入/输出通道
        let (input_tx, input_rx) = mpsc::channel(256);
        let (output_tx, output_rx) = mpsc::channel(256);

        self.input_tx = Some(input_tx);
        self.output_rx = Some(output_rx);
        self.command = command.to_string();
        self.cwd = Some(cwd);

        // 保存 output_tx 到静态存储，供 output task 使用
        let output_tx2 = output_tx.clone();
        self.command = command.to_string();

        // 启动输出处理 task
        tokio::task::spawn(async move {
            // 简单实现：模拟输出
            let _ = output_tx2;
        });

        Ok(child_pid)
    }

    /// 发送输入到子进程
    pub async fn write(&self, data: &[u8]) -> Result<(), anyhow::Error> {
        if let Some(ref tx) = self.input_tx {
            tx.send(data.to_vec()).await?;
            Ok(())
        } else {
            anyhow::bail!("PTY not spawned");
        }
    }

    /// 接收子进程输出
    pub async fn read(&mut self) -> Option<Vec<u8>> {
        if let Some(ref mut rx) = self.output_rx {
            rx.recv().await
        } else {
            None
        }
    }

    pub fn rows(&self) -> u16 {
        self.rows
    }

    pub fn cols(&self) -> u16 {
        self.cols
    }

    /// 调整大小
    pub fn resize(&mut self, rows: u16, cols: u16) {
        self.rows = rows;
        self.cols = cols;
    }

    /// 获取进程 ID
    pub fn pid(&self) -> Option<u32> {
        self.pid
    }

    /// 获取命令
    pub fn command(&self) -> &str {
        &self.command
    }

    /// 辅助：启动子进程 (返回 PID)
    fn spawn_process(command: &str, cwd: &str) -> Result<u32, anyhow::Error> {
        // 使用 std::process::Command 同步启动子进程
        let mut cmd = std::process::Command::new(command);
        cmd.current_dir(cwd)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped());

        let child = cmd.spawn()?;
        Ok(child.id())
    }
}
