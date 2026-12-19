# Backup Manager 备份管理器

[English](README.md) · [下载](https://github.com/yemuysy/backup-manager/releases) · [任务示例](docs/examples.zh-CN.md) · [局域网指南](docs/network.zh-CN.md) · [恢复指南](docs/recovery.zh-CN.md)

把工作目录备份到另一块盘，从局域网电脑拉取文件，或为 Docker Compose 项目创建快照。可以在同一窗口查看历史版本，恢复到独立目录。

<!-- gallery -->

[下载成品](https://github.com/yemuysy/backup-manager/releases/latest) · [全部版本](https://github.com/yemuysy/backup-manager/releases)

[![CI](https://github.com/yemuysy/backup-manager/actions/workflows/release.yml/badge.svg)](https://github.com/yemuysy/backup-manager/actions) [![Release](https://img.shields.io/github/v/release/yemuysy/backup-manager)](https://github.com/yemuysy/backup-manager/releases) [![MIT](https://img.shields.io/badge/license-MIT-25805f)](LICENSE)

![备份概览与最近任务](docs/screenshots/zh-CN/overview.png)

桌面界面使用示例数据。

## 历史快照和独立恢复入口

![历史快照和独立恢复入口](docs/screenshots/zh-CN/detail.png)

<!-- /gallery -->

从 0.3 版起，Windows、macOS 和 Linux 都提供完整桌面应用。任务引擎和传输工具使用 Rust，支持中英文切换。Tauri 2 在本机加载随程序分发的界面，无需启动网页服务器。

## 语言与默认备份位置

![通用设置与手动检查更新](docs/screenshots/zh-CN/settings.png)

Windows 和 Linux 在侧栏底部点击「设置…」或按 **Ctrl+,**。macOS 从应用菜单打开，快捷键是 **⌘,**。在「通用」中选择「跟随系统」「简体中文」或「English」。首次使用跟随系统，中文系统使用简体中文，其他系统使用英文。切换立即生效，软件会在本机记住选择。已有任务名、路径和恢复密钥文件名保持不变。系统对话框和外部工具可能使用各自的语言。

在「设置」点「更改位置」可指定新任务的默认目录。Windows 检测到 E 盘时默认建议 `E:\BackupManager`，也可以选择其他盘的子目录。没有 E 盘时和 macOS、Linux 一样，默认使用用户主目录下的 `BackupManager`。此设置不会迁移已有仓库。

## 桌面界面操作

点页面标题左边的按钮可以收起或展开侧栏。在「备份任务」和「运行日志」使用 Ctrl+F，macOS 使用 Command+F。任务列表支持查找任务名和路径，日志可按显示的内容过滤。展开「任务详情」查看来源和仓库。外观和减少动态效果跟随系统设置。没有操作在执行时可按 Esc 关闭弹窗。

「运行日志」只搜索最近 300 条可读记录，跳过损坏的记录和超过 1 MiB 的单行，原日志文件保持不变。「历史快照」按从新到旧显示，每页最多 100 份。在列表上方或下方选择首页、上一页、下一页或末页。每次翻页都会重新向备份工具读取列表。如果翻页时提示列表已更新，请选择「从第一页重新加载」。在恢复窗口核对任务、时间和完整编号。如果无法访问仓库配置，请检查备份盘或共享连接并重试。新任务可能尚未完成首次备份。

计划、任务目的地、保留份数和恢复位置仍在对应任务中操作。语言和默认目录即时保存。如果保存失败，请检查权限后重试。关闭应用不会取消已有的系统计划，也不会新增后台监听。

## 下载安装

打开 [发布页](https://github.com/yemuysy/backup-manager/releases) 的 **Assets**。下载以 **BackupManager** 开头的桌面包，用 `SHA256SUMS.txt` 核对文件摘要。以 **backup-transfer** 开头的独立包只包含命令行发送工具和指南。

| 系统 | 文件标识 | 使用方法 |
| --- | --- | --- |
| Windows x64 | `Setup-x64.exe` 或 `windows-x64.zip` | 运行安装程序，或完整解压后打开 `BackupManager.exe`。需要 WebView2。 |
| Apple 芯片 Mac | `macOS-arm64.dmg` | 将应用拖入「应用程序」后再启动。 |
| Intel Mac | `macOS-amd64.dmg` | 使用 Intel 版本，复制到「应用程序」。 |
| Linux x86-64 或 ARM64 | `linux-amd64` 或 `linux-arm64` | 安装 DEB，或解压 tar.gz 后运行 `./BackupManager/backup-manager`。 |

Linux 包基于 Ubuntu 24.04 构建，依赖 GTK 3、WebKitGTK 4.1 和 xdg-utils。旧发行版可能缺少兼容的运行库。Windows 包未签名，macOS 使用临时签名，未经 Apple 公证。若系统拦截安装，请遵循所在组织的安全要求。请保留程序自带的 `bin` 目录。

## 第一次备份和恢复

1. 在测试目录中放入一个文本文件。在「设置」点击「更改位置」，选择另一块盘上的现有目录，避开源目录和程序目录。
2. 建立本机目录任务，使用加密模式、手动执行，保留份数选 **0**。保存后点击「立即备份」。
3. 将桌面「备份恢复密钥」下对应任务的整个子目录另存到安全的离线设备。**恢复密码.txt 含明文密码**，请检查桌面是否正在同步到云盘。密钥和仓库要分开保存。
4. 修改测试文件，再备份一次。进入「历史快照」校验仓库，将旧版恢复到独立位置。比对文件后再启用定时计划。

## 支持的任务

| 任务 | 平台 | 行为 |
| --- | --- | --- |
| 本机、挂载的 NAS 或同步目录 | 三端 | Restic 加密快照，或每次按日期保存可直接打开的完整副本 |
| 局域网拉取 | 三端 | 通过 SFTP 连接内网 IPv4，使用 SSH 私钥和已核实的主机指纹 |
| 局域网推送 | 三端独立发送工具 | 从源电脑主动写入 SFTP 服务器 |
| Docker Compose | Linux 和 macOS 直接运行，Windows 在 WSL 内运行 | 短暂停止正在运行的项目容器，备份项目目录，再尝试启动这些容器 |
| WSL 目录与整机导出 | Windows | 需要已启动的发行版，整机导出仅手动运行 |

Compose 任务只覆盖项目目录中的文件。命名卷、外部数据库、项目外的挂载目录需要单独导出。云盘通过本地同步目录接入。软件不会自动开通云盘服务或 SSH 服务。

计划任务分别使用 Windows 任务计划程序、macOS 用户级 launchd 和 Linux 用户级 systemd 定时器。请保持程序路径稳定，执行时需具备相应用户会话、文件权限、挂载盘和服务。具体见[任务示例](docs/examples.zh-CN.md)。

## 从源码构建

准备稳定版 Rust 和对应平台的 [Tauri 系统依赖](https://v2.tauri.app/start/prerequisites/)。打包还需要 Node.js 以及[工作流](.github/workflows/release.yml)中的原生工具。Windows 使用 Git Bash。

```sh
cargo test --workspace --locked
cargo build --workspace --locked --release
bash scripts/package.sh preview-local
```

打包脚本下载并校验 Restic 0.20.0，使用临时数据验证备份和恢复，在 `release/` 中生成桌面包和发送端包。再次打包前请移走旧产物。单独执行 Cargo 构建时，需自行将配套工具放入程序旁的 `bin/`。请勿分发启用了 `qa` 的测试版。

```text
src/
  main.rs          任务校验、保留与恢复
  history.rs       日志尾读与快照分页
  settings.rs      macOS 原生设置菜单和窗口
  app.rs           桌面命令与定时任务入口
  keys.rs          恢复密钥和重新接入
  network.rs       传输工具调用
  platform/        Windows、macOS、Linux 与 Unix 公共逻辑
transfer/src/      Rust SFTP 客户端、发送、归档与副本校验
ui/                内嵌 HTML、CSS 和 JavaScript
engine.sh          Windows 调用 WSL 的辅助脚本
scripts/           各平台打包和安装配置
docs/              中英文说明与用例
.github/workflows/ 五组构建和标签自动发布
```

推送匹配版本的标签（如 `v0.3.2`）后，工作流检查五组产物的校验和，再自动发布到 GitHub Releases。手动运行仅生成预览产物。

桌面端和发送端共用 Cargo 工作区，无需 Go 工具链。[Restic](https://github.com/restic/restic) 是单独随包分发的第三方程序，遵循 [BSD 2-Clause 许可证](scripts/RESTIC-LICENSE.txt)。

## 版本、下载与恢复

打开「设置…」中的「版本与更新」，按需访问 GitHub 稳定版。Windows x64 便携版可以启动版本管理窗口。确认路径，完成任务并退出应用，输入 YES 后才更换主程序。下载包使用 GitHub 发布附件提供的 SHA-256 核验。摘要检查不等于代码签名。若第三方依赖变化，请单独解压完整包。

上次的可执行文件会保留在 Versions 目录。可在版本窗口选择回退。如果程序无法启动，先退出所有实例，把当前主程序另存，再将 Versions 下所需的文件复制回应用目录并恢复原文件名。此回退仅覆盖主程序，不迁移或恢复用户数据。首次安装没有旧版本。

主分支运行打包检查。推送与源码版本匹配的 vX.Y.Z 标签，所有必需平台测试、构建成功后自动发布正式附件。Windows 程序未签名，macOS 使用临时签名且未经公证。
