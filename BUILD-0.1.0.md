# 备份管理器 0.1.0

Windows x64 本地管理器。Rust + Tauri 2 + 系统 WebView2，前端为 ui/ 中的原生 HTML、CSS、JavaScript。可执行程序、WebView2Loader.dll 与 bin 目录必须放在一起。运行和恢复流程见同包的中文说明。

## 在 Ubuntu 交叉编译

构建机需要 Rust 稳定版、Windows GNU 目标、mingw-w64 x86-64 POSIX C/C++ 编译器。项目位于 /root/workspace/playground/backup-manager。

```bash
rustup target add x86_64-pc-windows-gnu
cargo build --locked --release --target x86_64-pc-windows-gnu
out=target/x86_64-pc-windows-gnu/release
mkdir -p dist/bin
cp "$out/backup-manager.exe" dist/BackupManager.exe
cp "$out/WebView2Loader.dll" dist/
cp engine.sh dist/bin/
```

把发行包 bin/ 下的 restic.exe、restic-linux 和 RESTIC-LICENSE.txt 一并放到 dist/bin/。依赖使用 [Restic 0.20.0 官方发布](https://github.com/restic/restic/releases/tag/v0.20.0) 中的 windows_amd64 与 linux_amd64，解压后核对 SHA-256。

- restic.exe  2683EB2B061F11568B9132AC0242F183BA4B3A0ED7630F1186A57E889C82A0E2
- restic-linux  C109579D3A1A4D26094BEF5400AC5645FCEB1043414C05F51B8FB48272001C72

## 维护

- src/main.rs 管理任务、路径校验、计划、快照、日志和恢复。src/keys.rs 生成桌面副本并接入仓库。src/app.rs 提供 Tauri 调用入口。
- 计划任务调用 BackupManager.exe --job 任务编号。只应由本程序保存任务时注册。程序不主动作系统开机启动。
- engine.sh 使用 Linux 原生 Restic 读取 Linux 目录。文件请保持 LF 换行。
- 正式版不启用 qa 功能。该功能依赖开发机临时目录和测试 Compose 项目，以程序旁的 sandbox-qa 为工作目录，测试用的临时数据、容器及可执行文件不在源码包内。不要把测试版当正式版分发。
- 已用临时样例验证 Windows 与 WSL 目录、Compose 项目备份和恢复、旧版本恢复、校验、接入、错误密码、跳过停止的 WSL。没有对真实 Ubuntu 整机导出或按日历触发的任务做端到端测试。
