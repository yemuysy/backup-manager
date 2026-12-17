use super::*;
use std::process::Command;

fn docker(j: &Job) -> Command {
    let mut cmd = proc("docker");
    cmd.current_dir(&j.src);
    cmd
}
pub fn compose(j: &Job, restic: &mut Command) -> R<String> {
    let dir = Path::new(&j.src);
    if ![
        "compose.yaml",
        "compose.yml",
        "docker-compose.yaml",
        "docker-compose.yml",
    ]
    .iter()
    .any(|n| dir.join(n).is_file())
    {
        return Err("请选择含 Compose 文件的项目目录".into());
    }
    let status = output(docker(j).args(["compose", "ps", "--status", "running", "-q"]))?;
    let ids: Vec<_> = status.split_whitespace().collect();
    if ids.is_empty() {
        return output(restic);
    }
    if !ids
        .iter()
        .all(|id| (12..=64).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_hexdigit()))
    {
        return Err("容器编号无效".into());
    }
    let result =
        output(docker(j).args(["stop", "-t", "60"]).args(&ids)).and_then(|_| output(restic));
    if let Err(e) = output(docker(j).arg("start").args(&ids)) {
        return Err(format!(
            "容器未能全部重启，请检查 docker compose ps -a。{e}"
        ));
    }
    result
}
use std::os::unix::fs::MetadataExt;

pub fn default_dir() -> PathBuf {
    home().join("BackupManager")
}
pub fn distros(_: bool) -> Vec<String> {
    vec![]
}
pub fn local_path(s: &str) -> R<()> {
    if !Path::new(s).is_absolute()
        || s.chars().any(char::is_control)
        || s.split('/')
            .skip(1)
            .any(|part| matches!(part, "" | "." | ".."))
    {
        return Err("请选择绝对子目录，例如 /home/alex/Documents 或 /Volumes/Backup/Documents，不带末尾斜杠".into());
    }
    Ok(())
}
pub fn open_dir(p: &Path) -> R<()> {
    let tool = if cfg!(target_os = "macos") {
        "/usr/bin/open"
    } else {
        "xdg-open"
    };
    proc(tool).arg(p).spawn().map_err(err)?;
    Ok(())
}
// Track the file-system boundary, not /dev/sdX or a volatile device number.
pub fn anchor(p: &Path) -> Option<PathBuf> {
    for cur in p.ancestors() {
        if let Some(parent) = cur.parent() {
            if let (Ok(a), Ok(b)) = (cur.metadata(), parent.metadata()) {
                if a.dev() != b.dev() {
                    return Some(cur.to_owned());
                }
            }
        }
    }
    None
}
pub fn is_online(p: &Path) -> R<()> {
    let prefix = if cfg!(target_os = "macos") {
        ["/Volumes", "", ""]
    } else {
        ["/media", "/mnt", "/run/media"]
    };
    if prefix
        .iter()
        .filter(|s| !s.is_empty())
        .any(|s| p.starts_with(s))
        && anchor(p).is_none()
        && !p.is_dir()
    {
        return Err("挂载位置不可用，请先连接目标盘或创建并选择现有目录".into());
    }
    Ok(())
}
pub fn check_anchor(p: &Path, expected: &str) -> R<()> {
    is_online(p)?;
    if !expected.is_empty() && anchor(p).as_deref() != Some(Path::new(expected)) {
        return Err("磁盘挂载点已变化，任务已停止。请检查磁盘连接".into());
    }
    Ok(())
}
pub fn install_file(path: &Path, body: &str, remove: bool) -> R<()> {
    if remove {
        if path.exists() {
            fs::remove_file(path).map_err(err)?;
        }
    } else {
        fs::create_dir_all(path.parent().unwrap()).map_err(err)?;
        let tmp = path.with_extension("new");
        fs::write(&tmp, body).map_err(err)?;
        fs::rename(tmp, path).map_err(err)?;
    }
    Ok(())
}
