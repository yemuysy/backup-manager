<p align="center">
  <img src="ui/badge.png" alt="" width="78" height="78">
</p>

<h1 align="center">Backup Manager · 备份管理器</h1>

<p align="center">用 Windows 管理备份，从 macOS、Linux 或 Windows 发送文件。<br>重要资料存进加密仓库，日常副本按日期直接浏览。</p>

<p align="center">
  <a href="https://github.com/yemuysy/backup-manager/releases">下载与版本</a> ·
  <a href="#五分钟试一次备份和恢复">快速开始</a> ·
  <a href="局域网备份指南.md">局域网互传</a> ·
  <a href="备份任务配置示例.md">任务示例</a> ·
  <a href="#从源码构建">源码构建</a>
</p>

## 选哪个版本

| 你想做什么 | 运行环境 | 下载文件 |
| --- | --- | --- |
| 双击安装图形管理器 | Windows x64，需 WebView2 | [下载 v0.2.1 安装程序 EXE](https://github.com/yemuysy/backup-manager/releases/download/v0.2.1/BackupManager-v0.2.1-Setup-x64.exe) |
| 免安装图形管理器 | Windows x64，需 WebView2 | [下载 v0.2.1 便携 ZIP](https://github.com/yemuysy/backup-manager/releases/download/v0.2.1/BackupManager-v0.2.1-windows-x64.zip) |
| 从 Windows 主动发送 | Windows x64 | [Windows x64](https://github.com/yemuysy/backup-manager/releases/download/v0.2.1/backup-transfer-windows-amd64-v0.2.1.zip) |
| 从 Mac 主动发送 | Apple 芯片 / Intel | [Apple 芯片](https://github.com/yemuysy/backup-manager/releases/download/v0.2.1/backup-transfer-darwin-arm64-v0.2.1.tar.gz) / [Intel](https://github.com/yemuysy/backup-manager/releases/download/v0.2.1/backup-transfer-darwin-amd64-v0.2.1.tar.gz) |
| 从 Linux 主动发送 | x86-64 / ARM64 | [Linux x64](https://github.com/yemuysy/backup-manager/releases/download/v0.2.1/backup-transfer-linux-amd64-v0.2.1.tar.gz) / [ARM64](https://github.com/yemuysy/backup-manager/releases/download/v0.2.1/backup-transfer-linux-arm64-v0.2.1.tar.gz) |

**图形管理器目前只支持 Windows。** 发送工具是独立的命令行程序。只想让 Windows 拉取 Mac 或 NAS 的文件时，对端开启 SSH/SFTP 即可，无需安装发送工具。Windows 本地文件夹和 SFTP 任务不依赖 WSL。

从 [Releases](https://github.com/yemuysy/backup-manager/releases) 下载对应平台的程序及 `SHA256SUMS.txt`。GitHub 自动生成的 Source code 只含源码。没有对应二进制包的历史标签可按下文自行构建。

安装程序按当前用户安装到 `%LOCALAPPDATA%\Programs\BackupManager`，可从开始菜单打开。免安装版请完整解压后运行。两个版本共用当前用户的任务和密码目录。卸载前请停用计划任务，卸载程序保留配置、仓库和恢复密码。程序未使用商业代码签名，请先核对文件来源和 SHA-256。

## 五分钟试一次备份和恢复

1. **准备样例。** 若用免安装版，完整解压 Windows 包，保留 `bin` 和 `WebView2Loader.dll`。在一个新文件夹放两份测试文件，记住其中一份的内容。
2. **准备密钥目录。** 加密模式需要在当前用户桌面手动建立 `备份恢复密钥` 文件夹。仅允许受信任的账号读取，避免同步到云端。想先试普通副本可以跳过这一步。
3. **建立任务。** 启动 `BackupManager.exe`，点「Windows 目录」。任务名填 `Demo`，选择测试文件夹，运行频率选「手动」，保留份数填 `0`。选择独立的空目录作为目标。没有 E 盘时，把自动填入的路径改成实际盘符。
4. **备份两次。** 保存后点「立即备份」，等待日志显示成功。修改测试文件再备份一次，在「历史快照」确认有两个版本。
5. **找回旧文件。** 选择较早的快照。加密仓库先点「校验仓库」，再「恢复到…」一个与源和仓库分开的目录。普通副本直接打开日期目录。检查旧内容是否正确，并确认源文件仍为新版本。

### 保存方式

| | Restic 加密仓库 | 普通日期目录 |
| --- | --- | --- |
| 适合 | 私人资料、代码、凭据、服务数据 | 需要用文件管理器直接打开的副本 |
| 版本 | 快照复用重复内容 | 每次完整复制，成功校验后发布为独立日期目录 |
| 校验 | 读取仓库并校验备份数据 | 对照每个版本的 SHA-256 清单 |
| 保留 | 0 保留全部，2 至 10000 按数量清理旧快照 | 保留全部，手动管理空间 |
| 默认位置 | `E:\BackupManager\Repositories\任务名` | `E:\BackupManager\Plain\任务名` |

Windows 目录和 SFTP 拉取可任选保存方式。WSL、Docker 和整机导出使用加密仓库。同一任务不要混用两种格式。加密仓库保护的是备份内容，任务名、路径、运行日志和已恢复的文件仍可被本机有权限的用户读取。

> [!IMPORTANT]
> 管理器首次初始化加密仓库时，会在桌面密钥目录生成任务子目录。里面的 `恢复密码.txt` 是**明文**。请把它连同 `任务.json` 保存到独立的离线介质。不要把唯一的密码副本放进待恢复的仓库。丢失全部密码后无法解密。普通日期目录的校验清单可以发现意外损坏，不能阻止有写权限的人同时篡改文件和清单。

## 跨设备备份

### Windows 主动拉取 Mac、Linux 或 NAS

在来源设备启用 SFTP，给专用账号授予源目录读取权限。在 Windows 选择「局域网 SFTP」，填写局域网 IPv4、端口、用户名、来源路径、本机 SSH 私钥路径和对端 Ed25519 主机指纹。先点「测试连接」，再保存任务。

- Mac 来源示例为 `/Users/alex/Documents`，Linux 为 `/home/alex/projects`，Windows OpenSSH 通常为 `/D:/Projects`。
- 无论是否加密落盘，SFTP 传输都经过 SSH。当前支持无口令专用私钥文件，请限制文件权限，并在对端核对主机指纹。不要把私钥内容粘贴到界面里。
- 加密拉取会重新读取远端文件，将归档流写入 Restic。快照中可能只显示一个 `files.tar`。恢复时会展开到新目录内的 `files/`，请预留解包空间。

### 其他电脑主动发送

接收端需有允许写入指定目录的 SFTP 账号。以下命令以 Apple 芯片 Mac 为例，替换地址、账号、主机指纹和路径后使用。默认加密发送需要发送端已安装 [Restic](https://restic.readthedocs.io/en/stable/020_installation.html)，并另行准备强随机密码文件。

```bash
./backup-transfer-darwin-arm64 push \
  -host 192.168.1.10 -port 22 -user backupuser \
  -key "$HOME/.ssh/backup_ed25519" \
  -fingerprint 'SHA256:替换为接收端主机指纹' \
  -src "$HOME/Documents" -dest '/E:/BackupManager/Repositories/MacDocs' \
  -password-file "$HOME/.backup-keys/macdocs.txt"
```

接收端选择「历史快照 → 打开外部仓库」，提供仓库位置和单独取回的密码文件路径，即可查看、校验和恢复。普通副本请改用独立的目标目录，将 `-password-file …` 替换为 `-encrypted=false`。更多例子见 [局域网备份指南](局域网备份指南.md)。

### NAS 与云盘

- **SMB** 可在资源管理器先连接共享，在「Windows 目录」填写 `\\NAS\Backups\PC01\Projects` 等子目录。共享权限和传输加密取决于 Windows 与 NAS 配置。
- **云盘** 支持客户端已经同步到本地的文件夹，暂未直连 WebDAV、S3 或网盘 API。本机写入成功后还要核对云端同步状态。请勿让多台电脑同时修改同一个仓库。

## WSL 与 Docker

| 任务 | 来源示例 | 行为 |
| --- | --- | --- |
| WSL 目录 | `/home/alex/projects` | 在 Linux 中读取和恢复，使用原生 Restic |
| Docker 服务 | `/srv/vaultwarden` | 暂停该 Compose 项目正在运行的容器，备份目录，尝试重新启动原有容器 |
| WSL 整机 | 选择发行版 | 仅手动导出，恢复得到 tar 文件，需要另行导入 |

Docker 任务只覆盖项目目录。**外部数据库、目录外的绑定挂载和命名卷要另外备份。** 先安排短暂停机时间，结束后检查容器状态。可参考 [Vaultwarden 密码库和 Portainer 示例](备份任务配置示例.md)。

Windows 计划任务支持每天、每周日和每月 1 日。用户需要已登录且电脑未休眠。Ubuntu 停止时会跳过相关任务，不主动启动 Ubuntu，错过后需手动补跑。Windows 目录任务自动排除 VHD、VHDX 和桌面恢复密钥目录。

## 代码结构

- [src/](src/) 使用 Rust 和 Tauri 连接桌面界面、Windows 计划任务、WSL 与 Restic。[ui/](ui/) 包含本地 HTML、CSS 和 JavaScript 界面。
- [transfer/](transfer/) 使用 Go 实现独立的 SSH/SFTP 传输工具。它能跨平台编译，接收端无需安装桌面管理器。序列化归档、文件复制和校验集中在这里。
- [engine.sh](engine.sh) 在 Linux 环境中协调 WSL 文件读取、Compose 停启和 Restic 操作。

## 从源码构建

构建环境为 Linux x86-64 或 WSL Ubuntu。需要 Rust、MinGW-w64、Go（版本见 [go.mod](transfer/go.mod)）、Node.js、Git、curl、NSIS、zip、unzip 和 bzip2。前端是原生 HTML、CSS、JavaScript，无需安装 npm 依赖。

```bash
git clone https://github.com/yemuysy/backup-manager.git
cd backup-manager
sudo apt-get update
sudo apt-get install -y gcc-mingw-w64-x86-64-posix g++-mingw-w64-x86-64-posix zip unzip bzip2 nsis
rustup target add x86_64-pc-windows-gnu
bash scripts/package.sh preview-local
(cd release && sha256sum --check SHA256SUMS.txt)
```

[打包脚本](scripts/package.sh) 校验固定版本的 Restic，运行 Go 测试、脚本语法检查和 Rust 发布构建，将 Windows 安装程序、免安装包与五个独立发送工具写入 `release/`。再次构建前请先移走上一次输出。仅开发发送工具可在 `transfer/` 下执行 `go test ./...` 和 `go build .`。

### 发布

在 [Actions](https://github.com/yemuysy/backup-manager/actions/workflows/release.yml) 里选择 **Run workflow** 可试打包，只生成可下载的构建产物。正式发布前请同步更新 Cargo、Tauri 和界面版本号。以发布 0.3.0 为例，提交版本改动后执行以下命令。

```bash
git tag -a v0.3.0 -m "Backup Manager 0.3.0"
git push origin v0.3.0
```

推送 `vX.Y.Z` 形式的新标签会触发构建。全部检查成功后，工作流创建 GitHub Release 并上传安装包和校验文件。带后缀的标签如 `v0.3.0-rc.1` 会生成预发布版本。已有标签不会自动补发。

### 验证范围

已使用隔离样例测试 Windows 和 WSL 目录、临时 Compose 服务、SFTP 双向传输、错误指纹、快照校验、旧版本恢复和文件篡改检测。跨平台构建通过不代表所有目标机器都已实测。首次接入真实 Mac、NAS、云盘或生产服务前，请用小目录完成一次备份和恢复。
