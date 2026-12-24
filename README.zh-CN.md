# JubitMind — 订阅舰队操作系统 + Vibe Mesh 套件

用你已经在付的订阅，同时跑 **8–16 个 AI 编程助手**：Claude Code、Codex CLI、Grok Build、Antigravity（`agy`）、OpenCode。设备可以是 Windows GPU 主机、MacBook、iPad 和两部手机。

简单即美：一个 Rust 程序、一个安静的手机驾驶舱、大约 25 分钟装完。不需要成为网络专家。

[English](README.md)

## 办公室（中心 + 外围）

| 设备 | 角色 |
| --- | --- |
| **Windows RTX 主机** | 机房。WSL2 + Ubuntu 24.04 跑助手。 |
| **MacBook** | 办公桌。SSH 进去查看、指挥。 |
| **iPad mini** | 雷达。一直开着驾驶舱。 |
| **iPhone A** | 语音指挥。助手卡住时直接口述回复。 |
| **iPhone B** | 真机验收。打开预览链接。 |
| **GL.iNet Comet IP-KVM** | 可选急救通道。主机没画面时用。 |

Tailscale 是这些设备之间的私人走廊。不用在路由器上开端口。

## 25 分钟安装

1. **Windows（10 分钟）。** 先运行 `vibe-mesh-setup/1-Click-Install-Windows.bat`（默认只读 `--check`），再用管理员执行 `--apply`。
2. **Ubuntu（10 分钟）。** 打开 Ubuntu 24.04，先 `--check` 再运行 `bash vibe-mesh-setup/scripts/wsl-setup.sh --apply`。
3. **Mac（3 分钟）。** 先 `--check` 再运行 `bash vibe-mesh-setup/scripts/mac-setup.sh --apply`，然后 `ssh rtx-wsl`。
4. **手机（2 分钟）。** 安装 Tailscale，打开 `tailscale serve` 给出的驾驶舱地址。

完整 25 分钟手册：[`docs/START-HERE.zh-CN.md`](docs/START-HERE.zh-CN.md) · [English](docs/START-HERE.md)

卡住了？把 [`vibe-mesh-setup/AI-SETUP-HELPER-PROMPT.md`](vibe-mesh-setup/AI-SETUP-HELPER-PROMPT.md) 整段贴给任意 AI 助手。

**Tailscale 规则：** 一台机器只留一个 Tailscale。Windows 已经装了，就不要在 WSL 里再开一份。

## 安装 `jubit`

不必先装 Rust：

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

Apache-2.0。见 [LICENSE](LICENSE)、[NOTICE](NOTICE)、[TRADEMARKS.md](TRADEMARKS.md)。
