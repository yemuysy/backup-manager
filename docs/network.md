# Backups over a private network

[简体中文](network.zh-CN.md) · [Examples](examples.md) · [Recovery](recovery.md)

## Pull a folder from another computer

1. Enable SFTP on the source computer. Give a dedicated account read access to the source tree. Allow only the client IP on the SSH port. Backup Manager does not install an SSH server.
2. Create a dedicated Ed25519 key pair on the client. Install only its public key on the source. Unattended operation currently requires a private key without a passphrase. Restrict it to your account and keep it outside every source and destination.
3. On the server, read the host key fingerprint from a trusted local console. On Linux or macOS run `ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub -E sha256`. For Windows OpenSSH use `ssh-keygen -lf "$env:ProgramData\ssh\ssh_host_ed25519_key.pub" -E sha256` in PowerShell.
4. In **SFTP**, enter the private IPv4 address, port (usually 22), user, local private key path, and the complete `SHA256:…` fingerprint. Use the absolute path seen by the SFTP account, such as `/Users/alex/Projects` or `/D:/Projects`. Omit the trailing slash.
5. Choose **Test connection**. Select a dedicated local destination, save a manual task and run it. Restore one sample file before scheduling it. If the host key changes, verify the new key on the server before updating the pin.

## Push from the source with the Rust sender

For standalone sender diagnostics, set the environment variable `BM_LANGUAGE` to `en` or `zh-CN`. Otherwise the sender checks the terminal locale and falls back to English.

Give the receiving account write access to a dedicated destination. Use the desktop application's `bin` folder or unpack the matching sender archive and rename the executable to `backup-transfer` (`backup-transfer.exe` on Windows). The standalone sender needs Restic on PATH or an explicit `-restic` path for encrypted uploads. Replace the address, fingerprint and paths below. Keep the password file offline as well.

```sh
./backup-transfer push -host 192.168.1.20 -port 22 -user backup \
  -key "$HOME/.ssh/backup_ed25519" -fingerprint 'SHA256:REPLACE_WITH_VERIFIED_VALUE' \
  -src "$HOME/Projects" -dest /srv/backups/laptop \
  -password-file "$HOME/.config/backup/repository-password"
```

Use a strong random password of at least 12 characters in a private text file. Start with an empty remote directory. Subsequent runs use the same repository and password. On the receiver, choose **Open external repository** and supply the local repository path and a local copy of the password file for recovery.

For directly readable copies, replace the password option with `-encrypted=false` and use a separate destination. Each run stores a full dated copy. SSH still protects the transfer. Anyone with access to the destination can read these files.

## NAS and sync folders

Mount the share first and test read/write access as the account running the task. Use a dedicated subdirectory. Keep synced files fully available offline, avoid concurrent writers, wait for upload completion and test a restore from a separate copy. There is no built-in cloud API or background receiver.
