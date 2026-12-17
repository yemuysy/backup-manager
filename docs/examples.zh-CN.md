# 备份任务配置示例

[English](examples.md) · [首页](../README.zh-CN.md) · [局域网设置](network.zh-CN.md) · [恢复备份](recovery.zh-CN.md)

请将示例中的名称、账号和路径换成自己的。使用目录选择器或填写不带末尾分隔符的绝对路径。每个任务使用独立的空目录，目标不要放在源目录里面。

## 1. 恢复昨天的项目文件

在「快速创建」中选择本机目录任务。按运行软件的电脑选用对应格式。

| 系统 | 源目录 | 加密目标 | 恢复位置 |
| --- | --- | --- | --- |
| Windows | `D:\Projects` | `F:\Backups\Projects` | `D:\RestoreTest` |
| macOS | `/Users/alex/Projects` | `/Volumes/Archive/Projects` | `/Users/alex/RestoreTest` |
| Linux | `/home/alex/Projects` | `/mnt/archive/projects` | `/home/alex/restore-test` |

1. 挂载目标盘。任务取名「项目」。如果能重新生成依赖和编译结果，可在排除项中分两行填写 `node_modules` 和 `target`。
2. 选择加密、手动运行、保留 **0** 份（保留全部）。保存后点击「立即备份」，妥善另存[恢复密钥](recovery.zh-CN.md)。
3. 修改测试文件并再次备份。把第一次快照恢复到表中的恢复位置，确认恢复文件为旧版，工作目录仍然是修改后的版本。
4. 如需每晚 20:00 执行，编辑任务，选择每天，填写 **20:00**，启用并保存。下一次运行后查看日志。保留 **14** 份指最近 14 次快照，天数取决于实际备份次数。成功备份后可能自动删除超出的旧快照。

## 2. 在 NAS 保存能直接打开的照片

选择本机目录任务，源为照片目录。选择普通文件夹，保留份数填 **0**。Windows 可用 `\\nas\archive\Photos`，macOS 或 Linux 可用已挂载的 `/Volumes/archive/Photos` 或 `/mnt/archive/photos`。

打开已完成的日期目录，抽查照片。每次都会占用一个完整副本的空间，需要手动清理。以 `.partial-` 开头的目录尚未完成。密码和私密文件建议使用加密模式。

## 3. 在 Windows 拉取 Mac 上的项目

先按[局域网指南](network.zh-CN.md)在 Mac 设置 SFTP。Windows 上选择「局域网 SFTP」，填写 Mac 内网地址、账号和主机指纹，再选择 Windows 上的私钥。源目录填 `/Users/alex/Projects`，目标填 `F:\Backups\MacProjects`。测试连接成功后保存。加密任务恢复时会在本机展开归档。如需 Mac 主动发起，使用[发送工具](network.zh-CN.md)。

## 4. 用 Docker Compose 备份 Vaultwarden

先核对实际挂载。此例假定 Compose 将 `./data` 映射到 `/data`，数据库和附件都在其中。命名卷或外部数据库需单独备份。

- Windows 先手动启动 WSL。在「Docker 服务」里选择发行版，源填 Linux 项目路径（如 `/srv/vaultwarden`），目标选 Windows 本机目录（如 `F:\Backups\Vaultwarden`）。
- macOS 或 Linux 选择含 Compose 文件的本机项目目录。确认当前用户能够运行 Docker CLI 和 Compose 插件。
- 选好停机时段。软件临时停止项目中运行的容器，读取项目目录后尝试重新启动。结束后在项目目录检查 `docker compose ps`，确认密码库重新可用。
- 恢复到独立位置，核对 Compose 文件、数据库、附件和所需密钥。使用隔离的存储和端口验证，避免恢复的配置连接到生产数据。

## 5. 分开备份 WSL 工作目录和整机

高频备份选「WSL 目录」，填写 `/root/workspace` 等 Linux 路径。发行版已停止时会跳过任务。整机备份前保存工作并停止写入，手动选择「完整导出 WSL」。恢复文件为 `Ubuntu.tar`。不要直接复制正在使用的 VHDX 文件。

## 定时任务检查

每周在周日执行，每月在 1 日执行。请确认届时用户会话、目标盘和远程主机可用。移动便携版后重新保存计划以更新程序路径。首页更改默认位置只影响新任务建议路径。
