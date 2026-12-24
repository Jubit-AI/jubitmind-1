# MacBook 优先的中心辐射架构

JubitMind 是帮你调度**你已经在付的订阅**的工具。它不收集这些订阅，不经过 JubitMind 服务器转发登录，也不把厂商密码写进这个仓库。

你坐在 MacBook 前。Windows RTX 主机保持无头运行。手机和 iPad 只负责审批、预览或派活。

英文版：[`MACBOOK-FIRST-HUB.md`](MACBOOK-FIRST-HUB.md)

相关：[`START-HERE.zh-CN.md`](START-HERE.zh-CN.md) · [`SUBSCRIPTIONS.md`](SUBSCRIPTIONS.md) · [`MOBILE-AND-REMOTE.md`](MOBILE-AND-REMOTE.md) · [`VPN-AND-NETWORKING.md`](VPN-AND-NETWORKING.md)

---

## 订阅只留在你自己的设备上

你在哪里登录，会话就只留在哪里：

| 登录位置 | 会话存放处 |
| --- | --- |
| MacBook 上的 Grok Build / Cursor / ChatGPT / Antigravity | 这台 Mac 的应用数据和系统钥匙串 |
| `rtx-wsl` 命令行（`codex login`、`grok login --device-auth` 等） | 该 Ubuntu 用户的家目录 |
| 手机应用 | 这部手机。用来批准 device-auth 验证码，然后放下。 |

规则：

1. 只在**你的** Mac、**你的** RTX Ubuntu、或**你的**手机上输入凭据。不要把 token 贴进聊天、Issue、`vibe.toml` 或云端助手。
2. JubitMind 不向你要厂商密码。`jubit doctor` 只看 `PATH`，并在导出了 `ANTHROPIC_API_KEY` 时警告。它不读取 token 文件。
3. 远程云主机可以改文档和脚本，但看不到你的 Mac 钥匙串、Windows 磁盘或手机。登录要事后在那些设备上完成。
4. Device-auth 是安全桥梁：`rtx-wsl` 上的无界面 CLI 打印网址/验证码；你在已经持有订阅的 Mac 或手机上批准。

`vibe.toml` 只写工具名和分区名额。见 [`SUBSCRIPTIONS.md`](SUBSCRIPTIONS.md)。

---

## 设备分工

| 设备 | 角色 | 每天做什么 |
| --- | --- | --- |
| **MacBook** | 唯一日常驾驶舱 | 全部编码界面、品味检查、Diff 审阅、调度助手。保持凉、静、SSD 轻。 |
| **Windows RTX 3080** | 无头 GPU + 大容量保险库 | 插电、插网线，不当日常座位。大数据、多工作树、CUDA、Blender、Playwright。 |
| **iPad mini** | 雷达 | 桌上当第二屏；离开桌子时只看 Blocked / Ready。 |
| **iPhone A** | 语音指挥官 | 只处理 Blocked / PR Ready。口述一句 A/B 决定。 |
| **iPhone B** | 真机验收玻璃屏 | Safari 预览，例如 `http://rtx-wsl:8082`。 |

```mermaid
flowchart TB
  Mac["MacBook<br/>日常驾驶舱"]
  RTX["RTX 3080 + WSL2<br/>无头 GPU + 保险库"]
  iPad["iPad mini<br/>雷达"]
  PhoneA["iPhone A<br/>审批即走"]
  PhoneB["iPhone B<br/>真机验收"]

  Mac -->|"Herdr SSH / Remote-SSH / SMB"| RTX
  iPad -->|"驾驶舱一瞥"| RTX
  PhoneA -->|"Blocked / PR Ready"| RTX
  PhoneB -->|"预览 :8082"| RTX
  RTX -->|"tmux 工作树继续跑"| Mac
```

Mac 上你亲自审的工作树保持 3–4 个。重活放到 `rtx-wsl`。云端助手跑后台分区。一个助手 = 一棵工作树 = 一条分区。

---

## MacBook 连 RTX 的三条桥

Windows 插电时永不睡眠。安装 WSL2 Ubuntu 24.04，使用 **Windows** 的 NVIDIA 驱动（Ubuntu 里用 `nvidia-smi` 验证 CUDA）。加入 Tailscale。然后走这三条桥。你不用再坐到 Windows 桌前。

### 1. 助手与构建 — Mac 上的 Herdr → `rtx-wsl` SSH

1. 在 `rtx-wsl`：仅当 Windows **没有** 在跑 Tailscale 时，才执行 `sudo tailscale up --ssh`。一台机器只留一个 Tailscale。
2. 在 `rtx-wsl` 安装 Herdr Core。在 MacBook 打开 Herdr 应用。
3. 在 Mac 的 Herdr 窗口里，于 `rtx-wsl` 标签启动 Codex / Grok Build 工作树、`tsc --noEmit`（4 GB Node 堆）和 4 分片 Playwright。
4. 合上 Mac 也不会杀掉这些 tmux 会话。助手变成 Blocked 或 Ready 时，Herdr / JubitMind 会提醒你。

在 Mac 上：

```bash
ssh rtx-wsl
jubit wt backend -a codex --lane backend
jubit status
```

或不离开 Mac 终端，把工作树卸到机房：

```bash
bash vibe-mesh-setup/scripts/rtx-offload.sh --repo '~/apps/my-app' hud --lane ui -a grok
bash vibe-mesh-setup/scripts/rtx-offload.sh --apply --repo '~/apps/my-app' hud --lane ui -a grok
```

默认 `--check`（只打印 SSH 计划）。`--apply` 才会在 `rtx-wsl` 上创建工作树。

### 2. 编辑器与预览 — Grok Build / Cursor Remote-SSH

磁盘很重的仓库（瓦片、Blender/GNM 资产、多工作树游戏）用 Remote-SSH 指到 `rtx-wsl`。Mac 保留触控板、快捷键和界面。`node_modules`、`.venv`、端口 `:8082` 留在主机的内存和 NVMe 上。

`~/.ssh/config.d/jubit-fleet.conf` 已经转发预览端口：

```
LocalForward 8082 localhost:8082
```

`ssh rtx-wsl` 之后，在 Mac 打开 `http://127.0.0.1:8082`。

### 3. 保险库与少见的 3D 图形界面 — 访达 SMB + Sunshine / Moonlight

大文件留在 Windows：GNM 权重、LandsD HK 3DPN/DEM、`.blend` 母版、`.mp4` 渲染，以及 `D:\JubuddyAssetFactory\cache\*` 下的缓存。

Mac：访达 → 前往 → 连接服务器 → `smb://rtx-pc/jubit-vault`

极少需要 Blender 5.2 或 Unity 图形界面时，在 Mac 打开 Moonlight，经 Tailscale 配对 Windows 上的 Sunshine。看完就断开，让 GPU 回到 CUDA / Playwright。

只有需要远程重启保险时，才加 GL.iNet Comet KVM 或 Wake-on-LAN 插座。见 [`MOBILE-AND-REMOTE.md`](MOBILE-AND-REMOTE.md)。

---

## 三家付费助手从 MacBook 出发时住在哪

| 从 MacBook 看 | 主要职责 | 算力在哪跑 |
| --- | --- | --- |
| **Grok Build（Cursor）桌面版** | 快速 UI / Three.js / CSS、可视化 Diff、拉起少量云端助手 | Grok 云主机 + 经 Remote-SSH 的 `rtx-wsl` |
| **ChatGPT Codex（Herdr + 网页）** | 后台逻辑、Python/Rust、GNM/Blender 脚本、并行单测 | `rtx-wsl` 上 2–4 个 Codex 工作树 + Codex 云任务 |
| **Antigravity（浏览器标签）** | 多仓库架构、独立 PR/发布审计、迁移与发布 | 常驻 Antigravity 云主机 |

在 Mac 上登录各产品（或从 Mac 批准 device-auth）。RTX 上的命令行要等**你**在那边完成登录后才能跑。JubitMind 只启动已经在 `PATH` 里的程序。

---

## iPhone 双机和 iPad mini — 审批即走

手机上不要堆终端。Tailscale 连通后，这些就够：

1. **Herdr Mobile / JubitMind 驾驶舱** — 仅在 `rtx-wsl` 或 Mac 上的助手 Blocked 时推送。点一下回复 `1`，或口述一句。
2. **Grok Build 应用 + ChatGPT（Codex）应用** — 外出时口述 20 秒任务，在 iPad 上看状态，PR Ready 时点合并/批准。
3. **GitHub Mobile + Safari** — 打开 Vercel 预览或 `http://rtx-wsl:8082`，在真 iOS 屏幕上看 3D 帧率、触控 HUD 和音频。iPad mini 看更大的 Diff；iPhone 双机做口袋审批。

通知纪律：只响应 **Blocked** 和 **PR Ready**。Working 可以忽略。

20 秒提示词：

1. 目标 + 截图
2. 目录边界
3. 验收标准

---

## 可直接粘贴的文件

从本仓库复制即可。安装脚本在你加上 `--apply` 时会写入同样内容。

| 文件 | 放到 |
| --- | --- |
| [`.wslconfig`](../vibe-mesh-setup/templates/wslconfig) | `%USERPROFILE%\.wslconfig` — `autoMemoryReclaim=gradual` 放在 `[experimental]` |
| [Mac SSH 舰队配置](../vibe-mesh-setup/templates/ssh-jubit-fleet.conf) | `~/.ssh/config.d/jubit-fleet.conf` |
| [Mac 助手函数](../vibe-mesh-setup/templates/mac-helpers.sh) | `rtx`、`rtx-wt`、`rtx-gate` |

内存大约 32 GB 时 WSL 上限 24 GB；大约 64 GB 时上限 48 GB。Windows 安装脚本会按物理内存计算。

工作树和 `node_modules` 留在 Ubuntu 的 ext4 盘上。大缓存放到 `D:\JubuddyAssetFactory\cache\*`。

---

## 一次性真机清单

这些命令要在**你自己的**硬件上、`git pull` 之后执行。云端助手不能替你在主机或 Mac 上敲。

**Windows RTX（以管理员打开 PowerShell），先做只读检查：**

```powershell
vibe-mesh-setup\1-Click-Install-Windows.bat
vibe-mesh-setup\1-Click-Install-Windows.bat --apply
```

**WSL 里的 Ubuntu 24.04：**

```bash
nvidia-smi
bash vibe-mesh-setup/scripts/wsl-setup.sh
bash vibe-mesh-setup/scripts/wsl-setup.sh --apply
# 仅当 Windows 没有在跑 Tailscale 时：
sudo tailscale up --ssh
```

**MacBook：**

```bash
bash vibe-mesh-setup/scripts/mac-setup.sh
bash vibe-mesh-setup/scripts/mac-setup.sh --apply
ssh rtx-wsl
```

然后在**那台机器**上，用你自己的订阅登录命令行。

---

## 云端助手这次能做完什么

| 能在 JubitMind 仓库里完成 | 必须在你的设备上完成 |
| --- | --- |
| 文档、模板、`--check` / `--apply` 脚本、`jubit` 测试 | MacBook 的 Homebrew、Tailscale、Herdr、SSH、订阅应用登录 |
| 空跑 `mac-setup.sh --check` 和 `wsl-setup.sh --check` | Windows 永不睡眠、`.wslconfig`、WSL2、NVIDIA、SMB 共享、Sunshine |
| 保证密钥不进 git | iPhone / iPad 的 Tailscale 和审批应用 |

如果开着 Clash、WARP、屏幕使用时间或公司 VPN，先读 [`VPN-AND-NETWORKING.md`](VPN-AND-NETWORKING.md)，再排查 SSH。
