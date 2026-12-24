# JubitMind — 订阅舰队操作系统 + Vibe Mesh 套件

用你已经在付的订阅，同时跑 **8–16 个 AI 编程助手**：Claude Code、Codex CLI、Grok Build、Cursor（`agent`）、Antigravity（`agy`）、OpenCode，以及已在 `PATH` 上的 Copilot / DeepSeek / Hermes / Cline / Kimi / Qwen。

JubitMind 只负责整合。厂商登录留在**你的** Mac、**你的** RTX Ubuntu 或**你的**手机上。这个仓库不保存这些会话。

简单即美：一个 Rust 程序、一个安静的手机驾驶舱、大约 25 分钟装完。不需要成为网络专家。

[English](README.md)

## 办公室（MacBook 优先的中心辐射）

| 设备 | 角色 |
| --- | --- |
| **MacBook** | 唯一日常驾驶舱。编码界面、Diff、品味检查、调度助手。 |
| **Windows RTX 主机** | 无头 GPU + 大容量保险库。WSL2 跑重活助手。 |
| **iPad mini** | 雷达。一直开着驾驶舱。 |
| **iPhone A** | 语音指挥。助手卡住时直接口述回复。 |
| **iPhone B** | 真机验收。打开预览链接。 |
| **GL.iNet Comet IP-KVM** | 可选急救通道。主机没画面时用。 |

Tailscale 是这些设备之间的私人走廊。不用在路由器上开端口。

MacBook 优先手册：[`docs/MACBOOK-FIRST-HUB.zh-CN.md`](docs/MACBOOK-FIRST-HUB.zh-CN.md) · [English](docs/MACBOOK-FIRST-HUB.md)

## 25 分钟安装

1. **Windows（10 分钟）。** 先运行 `vibe-mesh-setup/1-Click-Install-Windows.bat`（默认只读 `--check`），再用管理员执行 `--apply`。
2. **Ubuntu（10 分钟）。** 打开 Ubuntu 24.04，先 `--check` 再运行 `bash vibe-mesh-setup/scripts/wsl-setup.sh --apply`。
3. **Mac（3 分钟）。** 先 `--check` 再运行 `bash vibe-mesh-setup/scripts/mac-setup.sh --apply`，然后 `ssh rtx-wsl`。
4. **手机（2 分钟）。** 安装 Tailscale，打开 `tailscale serve` 给出的驾驶舱地址。

完整 25 分钟手册：[`docs/START-HERE.zh-CN.md`](docs/START-HERE.zh-CN.md) · [English](docs/START-HERE.md)

卡住了？把 [`vibe-mesh-setup/AI-SETUP-HELPER-PROMPT.md`](vibe-mesh-setup/AI-SETUP-HELPER-PROMPT.md) 整段贴给任意 AI 助手。

**Tailscale 规则：** 一台机器只留一个 Tailscale。Windows 已经装了，就不要在 WSL 里再开一份。

## 安装 `jubit`

不必先装 Rust。按这台电脑选择安装方式。

**Windows 打包 zip（下载、解压、双击）：**

1. 打开 [GitHub Releases](https://github.com/M1zwell/jubitmind/releases/latest)，下载 `jubit-v*-x86_64-pc-windows-msvc.zip`。
2. 解压。
3. 依次双击 `1-Check-Setup.bat`、`2-Apply-Setup.bat`、`3-Start-JubitMind.bat`。

**Windows 一行安装（PowerShell）：**

```powershell
irm https://raw.githubusercontent.com/M1zwell/jubitmind/main/install.ps1 | iex
```

安装器会把 `jubit.exe` 放到 `%LOCALAPPDATA%\Programs\JubitMind`，并加入用户 `PATH`。只检查不安装：`.\install.ps1 -Check`。指定版本：`.\install.ps1 -Version v1.3.0`。

**macOS 打包 tar（下载、解开、双击）：**

1. Apple Silicon 下载 `jubit-v*-aarch64-apple-darwin.tar.gz`，Intel 下载 `jubit-v*-x86_64-apple-darwin.tar.gz`。
2. 解开并打开该文件夹。
3. 依次双击 `1-Check-Setup.command`、`2-Apply-Setup.command`、`3-Start-JubitMind.command`。

**macOS / Linux / WSL 一行安装：**

```bash
curl -fsSL https://raw.githubusercontent.com/M1zwell/jubitmind/main/install.sh | sh
```

或从源码编译：

```bash
cargo build --release
sudo install -m 755 target/release/jubit /usr/local/bin/jubit
jubit doctor
```

然后在你的应用仓库里：

```bash
jubit init                 # 生成 vibe.toml、.vibe/、AGENTS.md
jubit init --install-hooks # 合并助手 hook，不删你原来的配置
jubit up                   # 预检、手机地址、ASCII 二维码、启动驾驶舱
```

## 每天会用的命令

```bash
jubit doctor                 # 健康报告，可直接贴给助手
jubit init                   # 初始化这个仓库
jubit up                     # 启动驾驶舱并打印手机二维码
jubit wt hud --lane ui       # 新工作树 + tmux 助手（Mac 睡眠也不丢）
jubit status                 # ⚙️ 工作中  🟡 卡住  🟢 可预览
jubit logs hud               # 看 tmux 最后几行，弄清为什么卡住
jubit reply hud "用蓝色按钮"
jubit set ready -m "HUD 已对齐截图" --preview http://127.0.0.1:3000
jubit serve                  # 驾驶舱 http://127.0.0.1:7878
```

把驾驶舱放到 Tailscale 网络：

```bash
tailscale serve --bg 7878
```

然后在 iPhone / iPad 打开 `https://rtx-wsl.tailnet-name.ts.net`。

## 用订阅登录（不要用 API Key 顶替）

| 助手 | 登录 | 无界面 / 一句话任务 |
| --- | --- | --- |
| **Claude Code** | `claude setup-token`，并确保 **没有** 导出 `ANTHROPIC_API_KEY` | `claude -p "…"` |
| **Codex CLI** | `codex login` | `codex exec "…"` |
| **Grok Build** | `grok login --device-auth` | `grok -p "…"` |
| **Antigravity** | `agy login --no-browser` | `agy -p "…"` |
| **OpenCode** | 安装 `@opencode/cli`（不要装旧的 `opencode-ai`） | `opencode` |

Claude 注意：

- 如果环境变量里有 `ANTHROPIC_API_KEY`，Claude 会按 API 计费，而不是走 Pro/Max 订阅。`jubit doctor` 会警告。
- 订阅用法请避免 `claude --bare`。bare 模式不会读取 setup-token 登录。

各助手 hook 配置见 [`docs/HOOKS.md`](docs/HOOKS.md)。

## 手册

| 手册 | 内容 |
| --- | --- |
| [`docs/START-HERE.zh-CN.md`](docs/START-HERE.zh-CN.md) | 25 分钟从零到舰队 |
| [`docs/START-HERE.md`](docs/START-HERE.md) | 同一手册英文版 |
| [`docs/MACBOOK-FIRST-HUB.zh-CN.md`](docs/MACBOOK-FIRST-HUB.zh-CN.md) | MacBook 日常驾驶舱、三条 RTX 桥、订阅只留本机 |
| [`docs/MACBOOK-FIRST-HUB.md`](docs/MACBOOK-FIRST-HUB.md) | 同一手册英文版 |
| [`docs/SUBSCRIPTIONS.md`](docs/SUBSCRIPTIONS.md) | 各助手订阅登录、计费和名额表 |
| [`docs/MOBILE-AND-REMOTE.md`](docs/MOBILE-AND-REMOTE.md) | `tailscale serve`、两部手机、iPad、云主机、Herdr |
| [`docs/VIBE-CODER-PLAYBOOK.md`](docs/VIBE-CODER-PLAYBOOK.md) | 办公室经理流程和 20 秒提示词 |
| [`docs/HOOKS.md`](docs/HOOKS.md) | Hook 复制粘贴配置 |
| [`docs/VPN-AND-NETWORKING.md`](docs/VPN-AND-NETWORKING.md) | Tailscale 与 Clash、WARP、公司 VPN、手机单 VPN 共存 |

## 分区和 20 秒提示词

`vibe.toml` + [`AGENTS.md`](AGENTS.md) 把每个助手锁在自己的文件夹分区和名额上限里。

每条任务提示词尽量 20 秒说完：

1. **做什么 + 截图** — 要改什么，并附上现在的画面。
2. **文件夹边界** — 允许改哪些分区目录。
3. **完成标准** — 怎样才算可以预览。

## 开放状态协议

每个工作树写一份 `.vibe/status.json`：

```json
{
  "v": 1,
  "agent": "claude",
  "lane": "ui",
  "state": "blocked",
  "summary": "需要一张 HUD 截图",
  "preview_url": "http://127.0.0.1:3000",
  "tmux_session": "jubit-hud",
  "updated_at": "2026-12-24T15:00:00Z"
}
```

`state` 只能是 `working`、`blocked`、`ready`。助手可以调用 `jubit hook …` 或 `jubit set …`。驾驶舱读的是同一批文件。

## 许可证

MIT。见 [LICENSE](LICENSE)、[NOTICE](NOTICE)、[TRADEMARKS.md](TRADEMARKS.md)。
