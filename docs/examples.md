# Backup task examples

[简体中文](examples.zh-CN.md) · [Home](../README.md) · [Network setup](network.md) · [Restore a backup](recovery.md)

All names, accounts and paths are examples. Replace them with your own. Use the folder picker or an absolute path without a trailing separator. Give every task a separate, empty destination. Never place it inside the source.

## 1. Keep yesterday's project files

Create a **local folder** task under **Create a backup**. Select the row that matches the computer running the app.

| Computer | Source | Encrypted destination | Restore parent |
| --- | --- | --- | --- |
| Windows | `D:\Projects` | `F:\Backups\Projects` | `D:\RestoreTest` |
| macOS | `/Users/alex/Projects` | `/Volumes/Archive/Projects` | `/Users/alex/RestoreTest` |
| Linux | `/home/alex/Projects` | `/mnt/archive/projects` | `/home/alex/restore-test` |

1. Mount the backup volume. Name the task **Projects**. Exclude `node_modules` and `target` on separate lines only if these directories are reproducible.
2. Select encrypted storage. Start with a manual schedule and retention **0** to keep every snapshot. Save, then click **Back up now**. Secure the [recovery kit](recovery.md).
3. Edit a sample file and repeat. Restore the first snapshot into the restore parent. Confirm that the recovered file contains its earlier text and the working file still contains the edit.
4. For daily backups at 20:00, edit the task, select daily, enter **20:00**, enable the schedule and save. Review the next run in the log. A retention count of **14** keeps the latest 14 snapshots, regardless of how many days they span. Older snapshots can be deleted automatically after a successful backup.

## 2. Save readable photos on a NAS

Use a local folder task with a photos folder as the source. Choose ordinary folder storage and leave retention at **0**. On Windows use a share subdirectory such as `\\nas\archive\Photos`. On macOS or Linux use a mounted folder such as `/Volumes/archive/Photos` or `/mnt/archive/photos`.

Open a completed dated directory and check a photo. Each run needs space for another full copy. Manage old copies manually. A folder starting with `.partial-` is unfinished. Avoid this mode for passwords or private documents.

## 3. Pull a Mac project to a Windows PC

Set up [SFTP](network.md) on the Mac. On Windows choose **SFTP**, enter the Mac's private IP, account and host fingerprint, then select the private key on Windows. Use `/Users/alex/Projects` as the remote source and `F:\Backups\MacProjects` as the destination. Test the connection before saving. An encrypted restore extracts the archived files locally. Use the [sender](network.md) when the Mac should initiate the transfer instead.

## 4. Back up Vaultwarden with Docker Compose

Use this example only if the Compose file maps `./data` to `/data` and the database and attachments are inside that directory. Check the effective mounts first. A named volume or external database needs a separate backup.

- On Windows, start the WSL distribution manually. Choose **Docker Compose**, the distribution and a Linux project path such as `/srv/vaultwarden`. Use a local Windows destination such as `F:\Backups\Vaultwarden`.
- On macOS or Linux, choose the native project directory containing the Compose file. Make sure the Docker CLI and Compose plugin work for the signed-in user.
- Schedule a maintenance window. The task stops running project containers while reading the project tree, then attempts to restart them. Check `docker compose ps` in the project and confirm that the service works again.
- Restore to a separate location. Verify the Compose file, database, attachments and any required secrets. Test with isolated storage and ports. Never run the restored configuration against the live data.

## 5. Save WSL work separately from a full export

For frequent backups choose **WSL folder** and a Linux path such as `/root/workspace`. A stopped distribution is skipped. For a one-time distribution archive, save your work, stop active writers and choose **Export WSL distribution** manually. The export restores as `Ubuntu.tar`. Avoid copying live VHDX files.

## Schedule checklist

Weekly runs use Sunday and monthly runs use the first day. Check that the user session, destination and any remote host are available at the scheduled time. After moving a portable installation, save scheduled tasks again to update the executable path. Changing the home-screen default affects new task suggestions only.
