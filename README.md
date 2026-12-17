# 备份管理器 0.2.0

以 Windows 为管理端。Rust + Tauri 2 + WebView2。transfer/ 是独立的 Go SFTP 数据传输工具，提供 Windows、macOS 和 Linux 构建。旧版功能及 Restic 0.20.0 固定文件摘要见 BUILD-0.1.0.md。使用方法见《局域网备份指南》和《备份任务配置示例》。

## 构建

本地 Git 仓库位于 Ubuntu 的 /root/workspace/playground/backup-manager。版本标签 v0.1.0、v0.2.0。构建机需要 Rust 的 x86_64-pc-windows-gnu 目标与 MinGW、Go 1.27.5 和 Linux 基础工具。

```bash
set -eu
cargo build --release --locked --target x86_64-pc-windows-gnu
out=target/x86_64-pc-windows-gnu/release
mkdir -p dist/bin dist/Senders
cp "$out/backup-manager.exe" dist/BackupManager.exe
cp "$out/WebView2Loader.dll" dist/
cp engine.sh dist/bin/
cp 局域网备份指南.md dist/
cp transfer/NOTICES.txt dist/Senders/
cd transfer
go mod verify
go test ./...
for target in windows/amd64 linux/amd64 darwin/arm64 darwin/amd64
do
  name=backup-transfer-${target%/*}-${target#*/}
  if [ "$target" = windows/amd64 ]; then name="$name.exe"; fi
  CGO_ENABLED=0 GOOS=${target%/*} GOARCH=${target#*/} go build -ldflags="-s -w" -trimpath -o "../dist/Senders/$name" .
done
cd ..
cp dist/Senders/backup-transfer-windows-amd64.exe dist/bin/backup-transfer.exe
```

按 BUILD-0.1.0.md 校验并放入 restic.exe、restic-linux、RESTIC-LICENSE.txt。保留 engine.sh 的 LF 换行。正式版不启用 qa。勿将真实任务、密钥、登录数据和仓库提交到 Git。

## 测试与边界

- transfer/main_test.go 使用只监听回环地址的临时 SSH 服务，主机密钥和客户端密钥每次重新生成，SFTP 目录完全在内存中。测试包含错误指纹、明文校验与文件篡改、加密流的归档与解包、路径穿越拒绝。设置 TEST_EXE 和 TEST_RESTIC 为同平台的可执行文件绝对路径，可增加连续两次加密发送测试。
- 开发机通过 qa 构建及临时 fixture 执行 --test-lan、--test 和 --ui-test。测试版受路径限制，不可用于用户备份。Windows 与 Linux 已做本机样例测试。macOS、真实 NAS、不同机器、云盘客户端、整机导出和日历触发尚未做端到端测试。
- 加密拉取流式写入 Restic 的 files.tar，解包使用受限根目录，仅接受普通文件和目录。普通副本逐文件 SHA-256 验证并在成功后改名。外部仓库不负责轮转或清理，读取时请避免并发写入。发送端默认使用 Restic 加密，SSH 只接受匹配的主机指纹和密钥认证。
- 接入云盘的方式是本地同步目录。SMB 使用 Windows 自身的连接和授权。本程序不会自动开放网络服务或防火墙。
