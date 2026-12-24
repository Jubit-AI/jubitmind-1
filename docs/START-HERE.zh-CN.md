# 从这里开始 — 25 分钟从冷启动到手机舰队

这是完整的第一次安装手册。请按顺序做。你不需要成为网络专家。下面的命令都可以直接复制。

做完后你会得到：

- 一台保持清醒的 Windows RTX 主机，里面跑 Ubuntu 24.04
- Tailscale 把这台主机、MacBook、iPad mini 和两部 iPhone 连在一起
- 装好 `jubit`、初始化仓库，并在手机上打开驾驶舱
- 三个助手并行工作，卡住时用 iPhone 大约 10 秒回复

英文版：[`START-HERE.md`](START-HERE.md)

延伸阅读：

- 订阅和名额预算：[`SUBSCRIPTIONS.md`](SUBSCRIPTIONS.md)
- 手机、Tailscale HTTPS、远程运行环境：[`MOBILE-AND-REMOTE.md`](MOBILE-AND-REMOTE.md)
- 每天的办公室经理流程：[`VIBE-CODER-PLAYBOOK.md`](VIBE-CODER-PLAYBOOK.md)
- Hook 配置：[`HOOKS.md`](HOOKS.md)

---

## 桌上需要这些设备

| 设备 | 角色 |
| --- | --- |
| 带 NVIDIA RTX 显卡的 Windows 主机 | 机房。助手在这里跑。 |
| MacBook | 办公桌。SSH 进去查看、指挥。 |
| iPad mini | 雷达。一直开着驾驶舱。 |
| iPhone A | 语音指挥。口述回复。 |
| iPhone B | 真机验收。打开预览链接。 |
| GL.iNet Comet IP-KVM（可选） | 主机没画面时的急救通道。 |

用你已经在付的订阅即可（有哪几个用哪几个）：Claude Pro/Max/Ultra、ChatGPT Plus/Pro、Grok、Google Antigravity、通过 ChatGPT 或本机 Claude 登录的 OpenCode。

**永远只记一条 Tailscale 规则：** 一台机器只留一个 Tailscale。Windows 已经在跑，就不要在 WSL 里再开一份。

---

## 第 1 步 — Windows RTX 机房（10 分钟）

### 1.1 在 Windows 上确认显卡

打开 **PowerShell**（不要用 Ubuntu），运行：

```powershell
nvidia-smi
```

应能看到 RTX 型号、驱动版本和显存。如果失败，用 NVIDIA App 或 [nvidia.com/drivers](https://www.nvidia.com/drivers) 更新 **Windows** 驱动。不要在 WSL 里重装 NVIDIA 驱动。WSL 用的是 Windows 驱动。

### 1.2 运行一键安装

1. 把本仓库克隆或下载到 Windows 主机。
2. 右键 `vibe-mesh-setup/1-Click-Install-Windows.bat`，选择 **以管理员身份运行**。
3. 同意 UAC 提示。

脚本会做四件事：

- 插电时保持清醒（睡眠和休眠超时设为 0，并关闭休眠）。
- 按物理内存写入 `%USERPROFILE%\.wslconfig`：
  - 内存 ≥ 60 GB → WSL 上限 48 GB
  - ≥ 30 GB → 24 GB
  - ≥ 15 GB → 10 GB
  - 否则 → 6 GB
- 用 `wsl --install -d Ubuntu-24.04` 安装 Ubuntu 24.04。
- 如果 Windows 已经装了 Tailscale，会提醒你。

如果 WSL 要求重启，先重启，再从开始菜单打开 **Ubuntu 24.04**，创建 Linux 用户名。

### 1.3 装好 Ubuntu 软件包

在 Ubuntu 24.04 里：

```bash
cd /mnt/c/Users/alex/jubitmind
bash vibe-mesh-setup/scripts/wsl-setup.sh
```

如果你的 Windows 用户名不是 `alex`，改成你的用户名。如果克隆在别处，就 `cd` 到那个目录。脚本会安装 `git`、`tmux`、Node 22、Tailscale（仅当 Windows 没有在跑时）、可选的 Herdr，以及 Codex / OpenCode 命令行。

再到 Ubuntu 里检查显卡：

```bash
nvidia-smi
```

应看到同一块 RTX。如果 Windows 正常、Ubuntu 失败，重启一次 Windows，让 WSL 重新挂上驱动。

### 1.4 确认电脑不会睡眠

在 Windows PowerShell：

```powershell
powercfg /query SCHEME_CURRENT SUB_SLEEP STANDBYIDLE
powercfg /query SCHEME_CURRENT SUB_SLEEP HIBERNATEIDLE
```

两项的交流电（AC）值都应为 `0`。一键脚本已经设好。主机请保持插电。

---

## 第 2 步 — Tailscale 私人网络（5 分钟）

Tailscale 是设备之间的私人走廊。不用在路由器上开端口。

### 2.1 Windows 主机和 WSL2 只能选一边

RTX 这台机器上，Tailscale 只能放在一个地方：

| 情况 | 做法 |
| --- | --- |
| Windows 已安装 Tailscale | 留在 Windows。Ubuntu 里不要 `tailscale up`。 |
| Windows 没有 Tailscale | 在 Ubuntu 里安装，并运行 `sudo tailscale up --ssh`。 |

WSL 安装脚本已经按这个规则处理。

### 2.2 启动 Tailscale

**如果 Tailscale 在 Ubuntu 里（Windows 没有）：**

```bash
sudo tailscale up --ssh
```

用你稍后会在 Mac 和手机上使用的同一个 Tailscale 账号登录。

**如果 Tailscale 在 Windows 上：**

打开 Windows 的 Tailscale 应用，登录并保持运行。在 Ubuntu 里确认没有再开第二份：

```bash
tailscale status || true
```

### 2.3 把机房改名为 `rtx-wsl`

打开 Tailscale 管理后台（[login.tailscale.com](https://login.tailscale.com/admin/machines)）：

1. 找到 RTX 这台机器。
2. 改名为 `rtx-wsl`。
3. 可选：关闭这台机器的密钥过期，避免 180 天后 SSH 突然失效。

也可以在机器上执行：

```bash
sudo tailscale set --hostname=rtx-wsl
```

### 2.4 MacBook 加入并 SSH

在 Mac 上：

```bash
bash vibe-mesh-setup/scripts/mac-setup.sh
```

然后在 Mac 上登录 Tailscale，再执行：

```bash
ssh rtx-wsl
```

如果名字失败：

```bash
tailscale status
```

用列表里的机房主机名或 `100.x.y.z` 地址。Mac 安装脚本会在 `~/.ssh/config` 写入：

```
Host rtx-wsl
  HostName rtx-wsl
  User ubuntu
  ForwardAgent yes
```

如果你的 Ubuntu 用户名不是 `ubuntu`，请改 `User`。

手机和 iPad：从 App Store 安装 Tailscale，登录**同一个**账号，并保持连接。

---

## 第 3 步 — 安装 `jubit`、初始化仓库、打开驾驶舱（5 分钟）

请在 **RTX 主机的 Ubuntu** 里做（或通过 `ssh rtx-wsl`）。

### 3.1 安装程序

不需要先装 Rust：

```bash
curl -fsSL https://raw.githubusercontent.com/M1zwell/jubitmind/main/install.sh | sh
```

安装器会把 `jubit` 放到 `~/.local/bin`。如果这个目录不在 `PATH` 里：

```bash
echo 'export PATH="$HOME/.local/bin:$PATH"' >> ~/.bashrc
source ~/.bashrc
```

也可以从 git 仓库编译：

```bash
cargo build --release
sudo install -m 755 target/release/jubit /usr/local/bin/jubit
```

确认：

```bash
jubit doctor
```

先修好所有标成 `miss` 的项。如果看到 `ANTHROPIC_API_KEY` 警告：

```bash
unset ANTHROPIC_API_KEY
```

并从 `~/.bashrc` 删掉这行导出。Claude 必须走订阅登录，不能走 API Key。

### 3.2 登录你真正会用的助手

```bash
claude setup-token          # 或者直接运行 `claude` 完成 /login
codex login
grok login --device-auth
agy login --no-browser
```

细节和名额预算见 [`SUBSCRIPTIONS.md`](SUBSCRIPTIONS.md)。

### 3.3 初始化仓库

```bash
cd ~/my-app
jubit init
jubit init --install-hooks
```

`jubit init` 会写入 `vibe.toml`（backend / ui / ops 三个分区）、`.vibe/`、`AGENTS.md`，并在需要时把 `.vibe/` 追加进 `.gitignore`。`--install-hooks` 会把 hook 命令合并进现有的 Claude / Codex / Grok / Antigravity / OpenCode 配置，**不会删掉你原来的其他键**。

### 3.4 启动驾驶舱

```bash
export JUBIT_NTFY_TOPIC="jubit-$(whoami)-$(hostname)"
jubit up --ntfy-test
```

`jubit up` 会打印：

- 本机地址 `http://127.0.0.1:7878`
- Tailscale 地址，例如 `http://100.64.12.34:7878`
- HTTPS 一行命令 `tailscale serve --bg 7878`
- 一张可扫描的 ASCII 二维码

这个终端请保持打开。按 Ctrl+C 才会停。

如果希望手机直接打开 Tailscale IP：

```bash
jubit up --bind 0.0.0.0:7878
```

更推荐的手机路径（HTTPS、仅 tailnet、路由器不用开端口）：

```bash
tailscale serve --bg 7878
```

然后在手机打开 Tailscale 打印的 HTTPS 地址，例如 `https://rtx-wsl.tailnet-name.ts.net`。

### 3.5 iPad mini 和 iPhone A — 添加到主屏幕

1. 确认 iPad 和 iPhone A 的 Tailscale 已连接。
2. 扫描 `jubit up` 的二维码，或输入 `tailscale serve` 给出的 HTTPS 地址。
3. 在 Safari：分享 → **添加到主屏幕**。名称填 `JubitMind`。
4. 打开主屏幕图标。应看到 **Needs You / Ready to Preview / Working**。

### 3.6 ntfy 手机提醒

1. 在 iPhone A 安装 **ntfy** 应用。
2. 订阅与 `JUBIT_NTFY_TOPIC` 相同的主题。
3. `jubit up --ntfy-test` 应弹出 “JubitMind test ping”。
4. 之后助手变成卡住或可预览时，这台手机会收到提醒。

### 3.7 iPhone B — 真机验收

iPhone B 是预览手机。Ready 卡片出现预览链接时，用 Safari 打开。

如果应用预览服务在机房监听 8082 端口，iPhone B 打开：

```
http://rtx-wsl:8082
```

这要求预览服务绑定 `0.0.0.0:8082`（不能只绑 `127.0.0.1`），或者你再执行：

```bash
tailscale serve --bg --https=8443 8082
```

然后打开 Tailscale 打印的 HTTPS 地址。iPhone B 必须登录同一个 Tailscale 账号。

---

## 第 4 步 — 第一次开 3 个并行工作树，再从 iPhone 回复卡住的助手（5 分钟）

在机房的应用仓库里：

```bash
jubit wt backend -a codex --lane backend
jubit wt ui -a grok --lane ui
jubit wt review -a claude --lane ops
```

每条命令会创建兄弟目录 `wt-<任务>`，写入 `.vibe/status.json`，并在 tmux 会话 `jubit-<任务>` 里启动助手。合上 Mac 也不会杀掉它们。

给每个助手一条 20 秒提示词（见 [`VIBE-CODER-PLAYBOOK.md`](VIBE-CODER-PLAYBOOK.md)）。UI 分区示例：

```
把主按钮改成和附图一致。
文件夹边界：只许改 src/ui 和 app。
完成标准：按钮是蓝色、高度 44px，并执行 jubit set ready -m "UI 按钮已对齐截图" --preview http://127.0.0.1:3000
```

在电脑上看状态：

```bash
jubit status
```

或者让 iPad 一直开着驾驶舱。

### 用 iPhone 在 10 秒内回复卡住的助手

1. iPhone A 的 ntfy 提示 **Needs you**。
2. 点开驾驶舱（主屏幕图标）。
3. 在黄色卡片上点 **Peek Logs**。先看 tmux 最后几行，弄清它为什么卡住。
4. 在输入框里口述一句短回复（iOS 键盘麦克风）。例如：`用蓝色按钮，高度保持 44px`。
5. 点 **Send**。Jubit 会把这句话打进该助手的 tmux 会话，并把卡片标成 Working。

也可以在 Mac 上回复：

```bash
jubit logs ui --lines 30
jubit reply ui "用蓝色按钮，高度保持 44px"
```

Working 卡片可以忽略。只处理 Blocked 和 Ready。

---

## 附录 A — GL.iNet Comet IP-KVM 带外急救

主机开着但你看不见画面时用（Windows 更新、黑屏、SSH 之前 WSL 卡住）。

1. 把 Comet 接到主机：HDMI 输入、USB 键鼠、电源、网线或 Wi-Fi。
2. 如果 Comet 支持 Tailscale，加入同一个账号；否则走局域网。
3. 用 Mac 或 iPad 打开 Comet 网页控制台。
4. 应能看到主机的真实屏幕。登录 Windows，打开 Ubuntu，运行 `jubit doctor`。
5. 如果卡在 Windows 登录界面，用 Comet 键盘操作。如果固件更新后 BIOS 虚拟化被关掉，打开 Intel VT-x 或 AMD SVM，保存并重启。

Comet 不能替代 Tailscale。它是门垫下的备用钥匙。

---

## 附录 B — 快速排错

| 现象 | 处理 |
| --- | --- |
| Windows 上 `nvidia-smi` 失败 | 更新 Windows NVIDIA 驱动并重启。 |
| Windows 正常、Ubuntu 失败 | 重启一次 Windows。不要在 WSL 里装 Linux 显卡驱动。 |
| WSL 提示虚拟化关闭 | 重启 → BIOS/UEFI → 打开 VT-x（Intel）或 SVM（AMD）→ 保存。 |
| `ssh rtx-wsl` 失败 | 两边运行 `tailscale status`。确认 RTX 上只有一个 Tailscale。检查 `~/.ssh/config` 的 User。 |
| 一台主机出现两个 Tailscale IP | 关掉 Windows **或** WSL 其中一边。只留一个。 |
| 手机打不开 `http://100.x:7878` | 改用 `jubit up --bind 0.0.0.0:7878`，或运行 `tailscale serve --bg 7878` 后打开 HTTPS 地址。 |
| 驾驶舱打开但是空的 | 工作树需要 `.vibe/status.json`。用 `jubit wt …` 启动。必要时把 `--root` 指到 `wt-*` 的父目录。 |
| Peek Logs 说没有 tmux 会话 | 启动时用了 `--no-launch`，或会话已退出。先 `tmux ls`，再重新 `jubit wt`。 |
| Claude 按 API 计费 | `unset ANTHROPIC_API_KEY`。不要用 `claude --bare`。在 Claude 里运行 `/status`。 |
| ntfy 没声音 | 手机主题和 `JUBIT_NTFY_TOPIC` 必须完全一致。允许通知。再跑一次 `jubit up --ntfy-test`。 |
| `jubit wt` 提示分区已满 | 仍有 Working 或 Blocked 的工作树占着名额。先完成（`jubit set ready`），或提高 `vibe.toml` 里的 `max_slots`。 |
| Hook 没反应 | GUI/CLI 必须能在 PATH 里找到 `jubit`。重新运行 `jubit init --install-hooks`。见 [`HOOKS.md`](HOOKS.md)。 |
| Codex 不跑新 hook | 在 Codex 里打开 `/hooks`，信任 jubit 这条 hook。 |
| 电脑还是睡着了 | 确认插着电。用以管理员身份重新运行一键安装。 |

安装卡住时，把 [`../vibe-mesh-setup/AI-SETUP-HELPER-PROMPT.md`](../vibe-mesh-setup/AI-SETUP-HELPER-PROMPT.md) 整段贴给任意 AI 助手。

这本手册之后每天会用的命令：

```bash
jubit doctor
jubit up
jubit wt <task> -a <agent> --lane <lane>
jubit status
jubit logs <task>
jubit reply <task> "短回复"
```
