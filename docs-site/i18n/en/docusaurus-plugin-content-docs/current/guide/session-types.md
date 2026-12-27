# Session Types

RiftTerm supports four terminal session types in one workspace:

- **SSH**
- **Local Terminal**
- **Telnet**
- **Serial**

## At a glance

| Session Type | Typical scenario | Key capabilities |
|--------------|------------------|------------------|
| SSH | Remote Linux / Unix administration | SFTP, OTP, resource / NVIDIA GPU / Ascend NPU / process / Docker monitoring, proxy, jump host, tunnels, algorithm preferences |
| Local Terminal | Local shell work, scripts, builds | Shared terminal UI, command history, split panes |
| Telnet | Legacy devices, lab environments, compatibility troubleshooting | Terminal workspace features with `Backspace Mode`, but not SSH-only features |
| Serial | Routers, switches, boards, embedded debug ports | Serial port settings, `Backspace Mode`, and terminal workspace features |

## SSH

SSH is the most capable session type in RiftTerm. It is the best fit when you need to:

- Log in to remote Linux / Unix hosts
- Browse and transfer remote files
- Use OTP, jump hosts, or proxies
- Watch remote resource, NVIDIA GPU, Ascend NPU, process, and Docker monitoring
- Configure port tunnels
- Fine-tune negotiated SSH algorithms

## Local Terminal

Local Terminal puts your local shell workflow inside the same RiftTerm workspace, for example:

- Running frontend or Rust builds locally
- Running scripts, reading logs, or using Git
- Comparing local and remote output side by side

Local Terminal supports these workspace features:

- Tabs
- Split panes
- Terminal search
- Command history and suggestions
- Optional line numbers, timestamps, and highlighting

When creating a local terminal, you can also choose:

- The shell path, such as `powershell.exe`, `cmd.exe`, `bash`, or `wsl.exe`
- The working directory

## Telnet

Telnet sessions are for:

- Maintaining older equipment
- Lab environments
- Compatibility scenarios where SSH is not available

For devices that expect specific erase behavior, Telnet also exposes `Backspace Mode` so you can choose `Ctrl+H (BS)` or `DEL (0x7F)`.

## Serial

Serial sessions connect to:

- Network device console ports
- Routers and switches
- Development boards, embedded devices, and debug ports

When creating a serial session, you can configure:

- Port
- Baud rate
- Data bits
- Parity
- Stop bits
- `Backspace Mode`

Serial sessions still live inside RiftTerm's tabbed and split workspace, so you can watch serial output in one pane while running commands in an SSH or local terminal pane.

## How to choose

A simple rule of thumb:

- Need the full remote workflow? Use **SSH**
- Need a local shell? Use **Local Terminal**
- Need a traditional remote terminal? Use **Telnet**
- Need a device console or debug port? Use **Serial**

## Mix them in one workspace

One of RiftTerm's strengths is that you can mix these session types in the same workspace, for example:

- SSH on the left to watch remote logs
- Local Terminal on the right to run packaging or Git commands
- A Serial tab open to watch device boot output

That is why some features are documented as session-specific. The workspace is shared, but the capability boundary still depends on the underlying session type.
