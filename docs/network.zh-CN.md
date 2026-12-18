# 局域网备份

[English](network.md) · [任务示例](examples.zh-CN.md) · [恢复指南](recovery.zh-CN.md)

## 用桌面软件拉取另一台电脑的目录

1. 在源电脑启用 SFTP，创建只能读取所需目录的专用账号。防火墙只允许客户端地址连接 SSH 端口。软件不会自动安装 SSH 服务端。
2. 在发起备份的电脑上创建独立的 Ed25519 密钥对。只将公钥交给源电脑。当前无人值守任务使用无口令的私钥文件，请限制为本人可读，放在所有备份源和仓库之外。
3. 直接在服务端可信终端核对主机指纹。Linux 和 macOS 可用 `ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub -E sha256`。Windows OpenSSH 可在 PowerShell 使用 `ssh-keygen -lf "$env:ProgramData\ssh\ssh_host_ed25519_key.pub" -E sha256`。
4. 在「局域网 SFTP」填写内网 IPv4、端口（一般为 22）、账号、本机私钥路径和以 `SHA256:` 开头的完整主机指纹。源目录使用远端账号看到的绝对路径，例如 `/Users/alex/Projects` 或 `/D:/Projects`，不要加末尾斜杠。
5. 点击「测试连接」。选独立的本地目标目录，先手动执行并恢复一个文件，再启用计划。主机指纹变化时，先在服务端查明原因再更新。

## 从源电脑主动推送

独立发送工具的提示语言可以用环境变量 `BM_LANGUAGE` 指定为 `en` 或 `zh-CN`。默认读取终端语言，未设置时使用英文。

接收方需为专用账号提供可写的 SFTP 目录。使用桌面程序的 `bin` 目录或单独下载发送端并将可执行文件改名为 `backup-transfer`。独立发送端使用加密模式时需要将 Restic 加入 PATH，或用 `-restic` 指定路径。

```sh
./backup-transfer push -host 192.168.1.20 -port 22 -user backup \
  -key "$HOME/.ssh/backup_ed25519" -fingerprint 'SHA256:REPLACE_WITH_VERIFIED_VALUE' \
  -src "$HOME/Projects" -dest /srv/backups/laptop \
  -password-file "$HOME/.config/backup/repository-password"
```

替换示例中的地址、指纹、账号和路径。首次使用空目录。密码文件使用至少 12 个字符的独立随机强密码，限制读取权限并另存离线副本。后续继续用同一密码和仓库。接收端可在「打开外部仓库」中选择本地仓库和单独取回的密码文件进行恢复。

如需每次保存完整、可直读的日期目录，将密码文件选项替换为 `-encrypted=false`，并使用另一个目标目录。传输仍经过 SSH，目标目录里的文件可被有权限的人直接读取。

## NAS 与云盘

先挂载共享，确认运行任务的账号可读写，选用独立子目录。使用同步盘时先将文件完整下载到本机，避免多台设备同时写仓库。等云端同步完成，再从另一份副本演练恢复。软件不直接调用云盘 API，也不常驻接收服务。
