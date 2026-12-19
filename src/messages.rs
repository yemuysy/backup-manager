//! Translate application messages at the display boundary. The on-disk
//! history and transfer protocol retain their original v0.3.0 values.
//! Never feed user-entered names, repository paths or keys into this function.
pub fn english(message: &str) -> String {
    let text = message.trim_end();
    let translated = match text {
        "无法访问仓库配置，请检查备份盘或共享连接。新任务可能尚未完成首次备份。" => "Cannot access the repository configuration. Check the drive or network share. A new task may still need its first backup.",
        "需要 SFTP 来源" => "Select an SFTP source.",
        "找不到任务" => "Task not found.",
        "文件夹尚未创建" => "This folder has not been created yet.",
        "请选择默认目录" => "Choose a default folder.",
        "任务不存在" => "Task not found.",
        "普通文件夹没有恢复密码" => "Plain copies have no recovery password.",
        "已保存桌面密码副本" => "Saved a copy of the password to the desktop.",
        "错误任务编号" => "Invalid task ID.",
        "没有任务" => "Task not found.",
        "备份" => "Backup",
        "任务已移除" => "Task removed.",
        "无法定位桌面" => "Cannot locate the desktop.",
        "密钥目录不能链接到仓库" => "The recovery folder cannot link to the repository.",
        "桌面密码副本不一致，已停止，请核对密钥" => "The desktop password differs from the local key. Check both copies before continuing.",
        "选择密钥子目录" => "Select the recovery kit subfolder.",
        "请选中包含 任务.json 和 恢复密码.txt 的文件夹" => "Choose the folder containing 任务.json and 恢复密码.txt.",
        "请选择加密任务密钥" => "Select an encrypted task's recovery kit.",
        "同一任务已存在" => "This task already exists.",
        "仓库未找到，请选择仓库现在所在的文件夹" => "Repository not found. Choose its current location.",
        "恢复密码文件不正确" => "Invalid recovery password file.",
        "没有与这份任务配置匹配的快照" => "No snapshots match this task.",
        "本机已有同编号的不同密钥，未覆盖" => "A different local key already uses this ID. It was not overwritten.",
        "已有操作正在运行，稍后重试" => "Another operation is running. Try again later.",
        "任务文件损坏" => "The task file is damaged.",
        "请填 Linux 绝对路径，例如 /root/workspace，不要使用挂载盘或 ~" => "Enter an absolute Linux path such as /root/workspace. Avoid mount points and ~.",
        "磁盘不可用，请先连接备份盘" => "Connect the backup drive first.",
        "路径无效" => "Invalid path.",
        "请填写 1 至 60 个字的任务名" => "Enter a task name of 1 to 60 characters.",
        "WSL 目录和 Docker 任务请使用本机盘符仓库" => "WSL and Docker tasks on Windows require a local drive.",
        "普通文件夹模式仅支持本机和 SFTP 来源，保留份数请设为 0" => "Plain mode supports only local and SFTP sources. Set retention to 0.",
        "保留数量应为 0 或 2 至 10000" => "Use 0 or a retention count from 2 to 10,000.",
        "检查计划时间" => "Check the scheduled time.",
        "未知任务类型" => "Unknown task type.",
        "WSL 任务仅限 Windows" => "WSL tasks require Windows.",
        "外部仓库仅供恢复" => "External repositories are for recovery only.",
        "请选择发行版" => "Select a distribution.",
        "完整导出仅支持手动执行" => "A full export must be run manually.",
        "不能将数据写入桌面恢复密钥目录" => "Do not store backups in the desktop recovery folder.",
        "SSH 私钥必须放在备份目录之外" => "Keep the SSH private key outside the backup folder.",
        "仓库不能与程序或密钥目录重叠" => "Keep the repository separate from the app and recovery keys.",
        "找不到源目录" => "Source folder not found.",
        "源目录不能与仓库或密钥目录重叠" => "Keep the source separate from the repository and keys.",
        "请使用 WSL 完整导出，不能直接备份运行中的虚拟磁盘" => "Use a full WSL export for a live virtual disk.",
        "任务编号错误" => "Invalid task ID.",
        "任务已不存在" => "This task no longer exists.",
        "未保存的任务" => "This task has not been saved.",
        "外部仓库只能接入和恢复" => "External repositories are for recovery only.",
        "此任务的来源、保存方式或位置已固定，请新建任务" => "Create a new task to change this source, storage mode or destination.",
        "每个任务要使用互不重叠的专用仓库" => "Choose a separate repository for each task. Repository paths cannot overlap.",
        "新仓库必须为空，请在目标下新建专用目录" => "Create an empty folder dedicated to this repository.",
        "移除任务" => "Remove task",
        "保存任务" => "Save task",
        "保留已有快照和密钥" => "Existing snapshots and keys were kept.",
        "任务设置已保存" => "Task settings saved.",
        "请选择独立的 Linux 恢复目录。" => "Choose a separate Linux restore folder.",
        "请选择普通 Linux 目录。" => "Choose an ordinary Linux folder.",
        "找不到 Compose 文件。" => "Missing Compose file.",
        "容器重启失败，请检查 docker ps -a。" => "Could not restart containers. Check docker ps -a.",
        "WSL 需要 Windows" => "WSL requires Windows.",
        "缺少恢复密钥，请从离线副本还原" => "Missing recovery key. Restore it from your offline copy.",
        "原仓库不在当前路径，已停止以避免在错误磁盘创建副本" => "The original repository is missing. Stopped to avoid writing to the wrong drive.",
        "目标不是空目录，拒绝初始化" => "Cannot initialize a repository in a nonempty folder.",
        "请先重新保存任务以确认挂载点" => "Save the task again to confirm the mount point.",
        "引擎未返回快照摘要，请检查历史" => "No snapshot summary returned. Check the snapshot history.",
        "无快照 ID" => "Missing snapshot ID.",
        "恢复" => "Restore",
        "校验" => "Verify",
        "快照" => "Snapshot",
        "发行版未运行，已跳过。请先手动打开 Ubuntu" => "Skipped because the distribution is stopped. Start it manually.",
        "已验证仓库结构和全部备份数据" => "Verified the repository structure and all backup data.",
        "普通文件夹请直接打开并复制需要的文件" => "Open the dated folder and copy the files you need.",
        "无效快照" => "Invalid snapshot.",
        "请在源目录之外恢复" => "Restore outside the source folder.",
        "请选择与源目录和仓库分开的恢复位置" => "Choose a location separate from the source and repository.",
        "不支持的操作" => "Unsupported operation.",
        "请使用 \\\\NAS\\共享名\\子目录，先在 Windows 资源管理器连接共享" => "Connect the share in File Explorer and use a subfolder such as \\\\NAS\\share\\backups.",
        "请输入局域网 IPv4 地址" => "Enter a private IPv4 address.",
        "请检查局域网 IP、SSH 端口和用户名" => "Check the LAN address, SSH port and username.",
        "请填写 SFTP 绝对路径，如 /Users/me/Documents 或 /D:/Projects，不带末尾斜杠" => "Use an absolute SFTP path such as /Users/me/Documents or /D:/Projects without a trailing slash.",
        "请填写对端 Ed25519 主机指纹，包含 SHA256: 前缀" => "Enter the Ed25519 host fingerprint including the SHA256: prefix.",
        "缺少传输工具，请重新解压完整程序" => "Missing transfer helper. Extract the full application package again.",
        "请选择含 config 的 Restic 仓库根目录" => "Choose the Restic repository folder containing config.",
        "密码文件必须单独存放" => "Store the password file separately.",
        "此仓库已接入" => "This repository is already connected.",
        "校验失败或仓库没有快照" => "Verification failed or the repository contains no snapshots.",
        "接收仓库" => "Open external repository",
        "仅允许查看、校验和恢复，保留本机密码文件路径" => "Recovery only. The app stores the local password file path.",
        "无效的日期目录" => "Invalid dated folder.",
        "此目录不存在或未完成" => "This folder is missing or incomplete.",
        "程序路径含控制字符" => "The application path contains control characters.",
        "请将应用复制到应用程序目录后再启用计划" => "Move the app to Applications before enabling schedules.",
        "缺少用户主目录" => "Home folder not found.",
        "请选现有独立目录，避开程序、配置和恢复密钥目录" => "Choose an existing folder separate from the app, settings and recovery keys.",
        "密钥位置不是独立目录" => "Keys require a separate directory.",
        "请选择含 Compose 文件的项目目录" => "Choose a project folder containing a Compose file.",
        "容器编号无效" => "Invalid container ID.",
        "请选择绝对子目录，例如 /home/alex/Documents 或 /Volumes/Backup/Documents，不带末尾斜杠" => "Choose an absolute subfolder such as /home/alex/Documents or /Volumes/Backup/Documents without a trailing slash.",
        "挂载位置不可用，请先连接目标盘或创建并选择现有目录" => "Mount unavailable. Connect the drive or select an existing folder.",
        "磁盘挂载点已变化，任务已停止。请检查磁盘连接" => "The mount point changed. Check the drive before restarting this task.",
        "请选择本地盘上的子文件夹，不能使用盘符根目录、相对路径或网络路径" => "Choose a local subfolder, avoiding drive roots, relative paths and network paths.",
        "缺少盘符或共享目录" => "Missing drive or network share.",
        "目标盘或网络共享未连接" => "The drive or network share is offline.",
        "请选择实际目录" => "Select a regular directory.",
        "文件名不是 UTF-8" => "Filename is not valid UTF-8.",
        "目录嵌套过深" => "Directory nesting is too deep.",
        "没有可备份的普通文件" => "No regular files to back up.",
        "归档路径越界或无效" => "Invalid or unsafe archive path.",
        "拒绝还原链接或特殊文件" => "Cannot restore links or special files.",
        "归档长度错误" => "Incorrect archive length.",
        "清单为空" => "Empty manifest.",
        "清单路径越界" => "Unsafe path in manifest.",
        "源和目标路径重叠" => "The source and destination overlap.",
        "清单文件名被占用" => "Reserved manifest filename already in use.",
        "文件大小变化" => "File size changed during the copy.",
        "目录属于不同任务" => "This folder belongs to a different task.",
        "未找到已完成的快照" => "No completed snapshots found.",
        "需要不带结尾斜杠的 SFTP 绝对路径" => "Enter an absolute SFTP path without a trailing slash.",
        "使用 backup-transfer push -h 查看参数" => "Run backup-transfer push -h for options.",
        "无效来源" => "Invalid source.",
        "未知命令" => "Unknown command.",
        "主机指纹不匹配，连接已拒绝" => "Connection refused because the host fingerprint does not match.",
        "需要局域网 IPv4" => "A private IPv4 address is required.",
        "请检查局域网地址、端口与用户" => "Check the LAN address, port and username.",
        "请核对主机指纹" => "Check the host fingerprint.",
        "无法读取无口令 SSH 私钥" => "Cannot read the SSH key. A private key without a passphrase is required.",
        "密钥认证失败" => "SSH key authentication failed.",
        "SSH 连接超时" => "SSH connection timed out.",
        "请选择本机绝对目录" => "Select an absolute local directory path.",
        "加密模式需要单独的 -password-file，-exclude 仅用于普通模式" => "Encrypted mode requires -password-file. Use -exclude only in plain mode.",
        "不要把私钥或密码文件放在源目录中" => "Keep private keys and password files outside the source folder.",
        "不能将普通文件写入加密仓库" => "Cannot write plain files into an encrypted repository.",
        "新仓库必须为空" => "New repositories must be empty.",
        "请提供至少 12 位的独立强密码文件" => "Use a separate password file with a strong password of at least 12 characters.",
        "工具路径含不能传给 Restic 的特殊字符" => "The executable path contains characters that Restic cannot accept.",
        "另一个任务仍未完成" => "Another task is still running.",
        _ => return formatted(text),
    };
    translated.to_owned()
}

fn formatted(text: &str) -> String {
    if let Some(rest) = text.strip_prefix("操作失败 (") {
        if let Some((code, reason)) = rest.split_once(")  ") {
            return format!("Operation failed ({code})  {}", english(reason));
        }
    }
    if let Some((summary, reason)) = text.split_once("，清理未完成：") {
        if summary.starts_with("快照 ") {
            return format!(
                "{}. Cleanup incomplete. {}",
                english(summary),
                english(reason)
            );
        }
    }
    if let Some((id, details)) = text.strip_prefix("快照 ").and_then(|s| s.split_once(" · ")) {
        if let Some((count, size)) = details.split_once(" 个文件 · 新增 ") {
            return format!("Snapshot {id} · Files {count} · Added {size}");
        }
    }
    if let Some((name, count)) = text
        .strip_suffix(" 个文件 · SHA256 校验通过")
        .and_then(|s| s.split_once(" · "))
    {
        return format!("{name} · Files {count} · SHA-256 verified");
    }
    if let Some(count) = text
        .strip_prefix("已验证 ")
        .and_then(|s| s.strip_suffix(" 个日期目录"))
    {
        return format!("Dated folders verified · {count}");
    }
    if let Some(count) = text
        .strip_prefix("认证成功，目录可读，共 ")
        .and_then(|s| s.strip_suffix(" 项"))
    {
        return format!("Connected. Items in remote folder · {count}");
    }
    for (source, target) in [
        ("已恢复并校验：", "Restored and verified in "),
        (
            "容器未能全部重启，请检查 docker compose ps -a。",
            "Some containers failed to restart. Check docker compose ps -a. ",
        ),
        (
            "请排除链接或重解析点 ",
            "Exclude the link or reparse point ",
        ),
        (
            "请排除符号链接或特殊文件 ",
            "Exclude the symbolic link or special file ",
        ),
        (
            "本机不支持此名称或有大小写冲突 ",
            "Unsupported filename or case collision · ",
        ),
        ("读取 ", "Reading "),
        ("复制 ", "Copying "),
        ("文件在读取期间发生变化 ", "File changed while reading "),
        ("SHA256 校验失败 ", "SHA-256 mismatch for "),
        ("目标不是普通目录 ", "Expected a regular directory at "),
        ("缺少参数 ", "Missing argument "),
        ("未知参数 ", "Unknown argument "),
        ("Restic 操作失败 ", "Restic failed with status "),
    ] {
        if let Some(value) = text.strip_prefix(source) {
            return format!("{target}{value}");
        }
    }
    // Preserve the original technical details from the OS or a third-party tool.
    text.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn translated_messages_preserve_user_paths() {
        assert_eq!(
            english("已恢复并校验：/home/备份/恢复"),
            "Restored and verified in /home/备份/恢复"
        );
        assert_eq!(
            english("操作失败 (1)  密钥认证失败"),
            "Operation failed (1)  SSH key authentication failed."
        );
        assert_eq!(
            english("快照 abc · 2 个文件 · 新增 1.25 MiB"),
            "Snapshot abc · Files 2 · Added 1.25 MiB"
        );
        assert_eq!(
            english("external failure /tmp/备份"),
            "external failure /tmp/备份"
        );
    }
}
