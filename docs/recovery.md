# Restore and verify a backup

[简体中文](recovery.zh-CN.md) · [Home](../README.md) · [Examples](examples.md)

## Keep the key separate

For an encrypted desktop task, look on your system Desktop under `备份恢复密钥/<task-id>/` after the first backup. Save the **whole folder** on a secure offline device.

| File | Purpose |
| --- | --- |
| `恢复密码.txt` | Plaintext Restic repository password. Anyone with this and the repository can read your files. |
| `任务.json` | Task ID, source and repository settings used to reconnect. May contain private host and path details. |
| `说明.txt` | Human-readable reminder of the task and repository location. |

Desktop folders may sync to cloud storage. Check who can access them. The app also keeps a working key under its local data directory. Do not rely on the original computer as your only copy. Losing every copy of the password can make recovery impossible.

## Restore an older version

1. Connect the correct disk and pause any process writing to the repository. For a WSL folder or WSL Compose backup, start the required distribution.
2. Go to **Snapshots** and select the task. Run the repository check. This reads the backup data and may take time.
3. If the list changed, reload it from the first page. Check the snapshot time and full ID before confirming. Choose a restore parent outside the source and repository. For WSL folders, choose a separate Linux directory within the distribution.
4. The app writes to a new `Restore-…` directory. For SFTP pulls, allow extra space for both the intermediate archive and the extracted files. Compare contents, permissions and application behavior before copying anything back.
5. For plain copies, open the completed date folder and copy the files you need. Do not treat a partial directory as a completed backup.

## Reinstall or move a repository

On a compatible system, open **Snapshots → Reconnect**, choose the offline task folder and provide the current repository location if it moved. Select the appropriate WSL distribution where applicable. Reconnected tasks start with scheduling and pruning disabled. Review source paths and key locations before enabling them.

For repositories created by the standalone sender or when original task paths do not apply on the new OS, open **Open external repository** with the repository folder and password file on the current computer. This mode is for recovery. SFTP pull snapshots opened as generic Restic repositories may contain `files.tar`. Inspect that archive in an isolated folder before extracting it.

## WSL distribution exports

Restore the archive first. In PowerShell, use a **new** distribution name and empty install directory. Replace the example paths before running.

```powershell
wsl.exe --list --verbose
wsl.exe --import Ubuntu-Recovery D:\WSL\Ubuntu-Recovery F:\RestoreTest\Restore-EXAMPLE\Ubuntu.tar --version 2
```

Check for conflicting services, ports and external mounts before starting the recovered distribution. Keep the original installation until you have verified the recovered data.

## Troubleshooting

- **Missing disk** — Verify the mounted share, volume name or drive letter. Do not initialize an empty replacement repository over the old path.
- **Password rejected** — Match the kit to the task ID and repository. Avoid editing password files.
- **Task removed** — Removing a task leaves repository data and recovery files in place. Reconnect with the matching kit.
- **Application settings** — Local state lives in `%LOCALAPPDATA%\YemuBackup` on Windows, `~/Library/Application Support/YemuBackup` on macOS or `$XDG_DATA_HOME/YemuBackup` on Linux (usually `~/.local/share/YemuBackup`). Keep this private.
