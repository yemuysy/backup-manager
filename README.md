# Backup Manager

[简体中文](README.zh-CN.md) · [Downloads](https://github.com/yemuysy/backup-manager/releases) · [Task examples](docs/examples.md) · [Network guide](docs/network.md) · [Restore guide](docs/recovery.md)

Back up a folder to a second disk, pull files from a computer on your LAN, or take a snapshot of a Docker Compose project. Browse previous versions and restore into a new directory from the same desktop window.

<!-- gallery -->

[Download](https://github.com/yemuysy/backup-manager/releases/latest) · [All releases](https://github.com/yemuysy/backup-manager/releases)

[![CI](https://github.com/yemuysy/backup-manager/actions/workflows/release.yml/badge.svg)](https://github.com/yemuysy/backup-manager/actions) [![Release](https://img.shields.io/github/v/release/yemuysy/backup-manager)](https://github.com/yemuysy/backup-manager/releases) [![MIT](https://img.shields.io/badge/license-MIT-25805f)](LICENSE)

![Backup overview and recent jobs](docs/screenshots/en/overview.png)

App interface shown with sample data.

## Snapshot history and restore options

![Snapshot history and restore options](docs/screenshots/en/detail.png)

<!-- /gallery -->

Version 0.3 brings the full desktop application to Windows, macOS and Linux. The interface supports English and Simplified Chinese. The Rust desktop application uses Tauri 2 and a bundled local interface. It runs without a browser tab or a web server.

## Settings and storage

![General preferences and manual updates](docs/screenshots/en/settings.png)

On Windows and Linux, open **Settings…** at the bottom of the sidebar or press **Ctrl+,**. On macOS, use the app menu or **⌘,**. In **General**, choose **English**, **简体中文** or **System default**. The default uses Simplified Chinese for Chinese locales and English elsewhere. Changes apply immediately and are remembered on this device. The app preserves task names, paths and recovery filenames. External tools and OS dialogs may use their own language.

Select **Change location** in Settings to set a default folder for new tasks. On Windows the initial suggestion is `E:\BackupManager` when E is available. Otherwise the app suggests `BackupManager` under your home directory, as it does on macOS and Linux. Changing this preference leaves existing repositories in place.

## Navigate the desktop app

Use the sidebar button next to the page title to show or hide navigation. In **Backup tasks** and **Activity**, use Ctrl+F on Windows or Linux, or Command+F on macOS. Search matches names and paths in the task list and visible activity text in the log. Expand **Task details** to see the source and repository. The app follows system appearance and reduced motion settings. Press Esc to close an idle dialog.

**Activity** searches the latest 300 readable events. The viewer skips malformed records and lines over 1 MiB, leaving the log file intact. **Snapshots** shows up to 100 entries per page, newest first. Use the first, previous, next and last page controls above or below the list. Each page reads a fresh list from the backup tool. If the list changes between requests, select **Reload from first page**. Check the task, timestamp and full ID in the restore dialog. If the repository configuration is unavailable, verify the backup drive or network share and retry. New tasks may need their first backup.

Schedules, task destinations, retention and restore targets stay with their tasks. Changes to language and the default folder apply immediately. If saving fails, check permissions and retry. Closing the app leaves existing system schedules in place and starts no background listener.

## Choose a download

Open **Assets** on the [releases page](https://github.com/yemuysy/backup-manager/releases). Compare the file digest with `SHA256SUMS.txt` before installing. Choose **BackupManager** for the desktop app. The smaller **backup-transfer** archives contain only the command-line sender and its guide.

| System | Desktop package | Start here |
| --- | --- | --- |
| Windows x64 | `Setup-x64.exe` or `windows-x64.zip` | Run the installer or extract the whole folder and open `BackupManager.exe`. Requires WebView2. |
| macOS Apple silicon | `macOS-arm64.dmg` | Copy Backup Manager to Applications before opening it. |
| macOS Intel | `macOS-amd64.dmg` | Use the Intel disk image and copy the app to Applications. |
| Linux x86-64 or ARM64 | `linux-amd64` or `linux-arm64` in DEB or tar.gz | Install the matching DEB or extract the archive and run `./BackupManager/backup-manager`. |

Linux packages are built on Ubuntu 24.04 and require GTK 3, WebKitGTK 4.1 and xdg-utils. Older distributions may lack compatible runtime libraries. Windows builds are unsigned. macOS uses ad hoc signing without Apple notarization. Follow your organization's security policy if the OS blocks the download. Keep the bundled `bin` directory with the application.

## Make a backup you can recover

1. Put a disposable text file in a test folder. In Settings, choose **Change location** to select an existing backup folder on another drive. Keep it separate from the source and application.
2. Create a local folder task, choose encrypted storage, leave retention at **0** and save it as a manual task. Click **Back up now**.
3. Copy the entire task folder from **Desktop → 备份恢复密钥** to secure offline storage. **恢复密码.txt contains the plaintext password.** Check whether your Desktop syncs to the cloud. Never keep your only key with the repository.
4. Change the file and back it up again. In **Snapshots**, verify the repository, restore the earlier snapshot to a separate directory, and compare the file with the original. Only then enable a schedule.

## What can I back up?

| Task | Where it runs | How it works |
| --- | --- | --- |
| Local folder, mounted NAS or synced folder | All three systems | Encrypted Restic snapshots or full, directly readable dated copies |
| SFTP pull | All three systems | Private IPv4, SSH key authentication and pinned host fingerprint |
| SFTP push | Rust sender on all three systems | Run on the source computer and write to an SFTP server |
| Docker Compose project | Linux and macOS directly, Windows through WSL | Briefly stops running project containers, backs up the project directory and attempts to restart those containers |
| WSL directory or distribution export | Windows | Directory tasks use a running distribution. A whole distribution export is manual. |

Compose tasks cover files under the project directory. Named volumes, external databases and bind mounts outside the tree need separate exports. Cloud support uses local sync folders. The app does not provision cloud accounts or start an SSH server.

Windows uses Task Scheduler, macOS uses a per-user launchd agent and Linux uses systemd user timers. Keep the app installed at a stable path. Scheduled jobs depend on the user session, permissions, mounted storage and any required services. See [worked examples](docs/examples.md) for paths and schedules.

## Build from source

Install stable Rust and the [Tauri system prerequisites](https://v2.tauri.app/start/prerequisites/) for your platform. Packaging also uses Node.js for checks and the native tools listed in the [workflow](.github/workflows/release.yml). Use Git Bash on Windows.

```sh
cargo test --workspace --locked
cargo build --workspace --locked --release
bash scripts/package.sh preview-local
```

The packaging command downloads and verifies Restic 0.20.0, exercises backup and recovery in a temporary directory, and writes the desktop and sender archives to `release/`. Move any previous output first. A bare Cargo build needs the matching helper executables placed in `bin/` beside the app. Never distribute builds with the `qa` feature.

```text
src/
  main.rs          Task validation, retention and restore
  history.rs       Activity tail reads and snapshot pagination
  settings.rs      Native macOS settings menu and window
  app.rs           Desktop commands and scheduled entry point
  keys.rs          Recovery kits and repository reconnection
  network.rs       Transfer helper integration
  platform/        Windows, macOS, Linux and shared Unix integration
transfer/src/      Rust SFTP client, sender, archives and copy verification
ui/                Embedded HTML, CSS and JavaScript
engine.sh          Windows-to-WSL helper
scripts/           Native packaging, icons and installer metadata
docs/              English and Simplified Chinese guides
.github/workflows/ Build matrix and tag-triggered GitHub Releases
```

Push a matching version tag such as `v0.3.2` to publish. Manual workflow runs create preview artifacts. The release job verifies checksums from all five builds before publishing.

The desktop and sender share a Cargo workspace. No Go toolchain is required. [Restic](https://github.com/restic/restic) is a separate third-party executable distributed under its [BSD 2-Clause license](scripts/RESTIC-LICENSE.txt).

## Updates and recovery

Open **Settings… → Version & updates** to check stable releases on demand. The Windows x64 portable updater checks the archive against the SHA-256 digest published by GitHub. The digest is not a code signature. Finish active tasks, close the app, check the destination and type YES to replace the executable. Extract a full release separately when dependencies change.

The previous executable is kept under Versions. Select Restore previous in the version dialog. If startup fails, exit all instances, save the current executable separately and copy the desired version back under its original filename. Rollback covers the main binary only. User files and settings are separate. No rollback exists on a fresh install.

Main branch builds produce test packages. Push a matching vX.Y.Z tag to publish after required checks pass. Windows packages are unsigned. macOS packages use ad hoc signing without notarization.
