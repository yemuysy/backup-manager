#![cfg_attr(windows, windows_subsystem = "windows")]
mod messages;
mod platform;
mod versions;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use chrono::Local;
#[cfg(windows)]
use platform::system;
use platform::{distros, local_path, schedule};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
#[cfg(windows)]
use std::os::windows::process::CommandExt;
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    time::Duration,
};
include!("keys.rs");
include!("network.rs");
type R<T> = Result<T, String>;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn root() -> PathBuf {
    let dir = std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    #[cfg(target_os = "macos")]
    if dir.ends_with("Contents/MacOS") {
        return dir.parent().unwrap().join("Resources");
    }
    dir
}
#[cfg(feature = "qa")]
fn data() -> PathBuf {
    root().join("sandbox-qa").join("YemuBackup")
}
#[cfg(not(feature = "qa"))]
fn data() -> PathBuf {
    platform::app_data()
}
fn key(j: &Job) -> PathBuf {
    data().join("Keys").join(format!("{}.txt", j.id))
}
fn txt(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}
fn rid() -> String {
    format!("{:032x}", rand::random::<u128>())
}
fn idok(s: &str) -> bool {
    s.len() == 32 && s.bytes().all(|b| b.is_ascii_hexdigit())
}
fn proc(p: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut c = Command::new(p);
    #[cfg(windows)]
    c.creation_flags(0x08000000);
    c.stdin(Stdio::null());
    c
}
fn raw(c: &mut Command) -> R<Output> {
    c.output().map_err(err)
}
fn output(c: &mut Command) -> R<String> {
    let o = raw(c)?;
    let s = String::from_utf8_lossy(&o.stdout).to_string();
    if !o.status.success() {
        let msg = String::from_utf8_lossy(&o.stderr)
            .lines()
            .filter(|l| !l.contains('\0'))
            .collect::<Vec<_>>()
            .join(" ");
        let desc = if msg.trim().is_empty() { &s } else { &msg };
        return Err(format!(
            "操作失败 ({})  {}",
            o.status.code().unwrap_or(-1),
            desc.trim().chars().take(480).collect::<String>()
        ));
    }
    Ok(s)
}
fn lock() -> R<std::fs::File> {
    platform::create_secret_dir(&data())?;
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .read(true)
        .open(data().join("activity.lock"))
        .map_err(err)?;
    file.try_lock()
        .map(|_| file)
        .map_err(|_| "已有操作正在运行，稍后重试".to_string())
}
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
struct Job {
    id: String,
    name: String,
    kind: String,
    distro: String,
    src: String,
    repo: String,
    excludes: String,
    period: String,
    time: String,
    keep: u32,
    enabled: bool,
    plain: bool,
    host: String,
    user: String,
    port: u16,
    identity: String,
    fingerprint: String,
    mount_anchor: String,
}
impl Default for Job {
    fn default() -> Self {
        Self {
            id: "".into(),
            name: "".into(),
            kind: "win".into(),
            distro: "Ubuntu".into(),
            src: "".into(),
            repo: "".into(),
            excludes: "".into(),
            period: "manual".into(),
            time: "20:00".into(),
            keep: 0,
            enabled: true,
            plain: false,
            host: String::new(),
            user: String::new(),
            port: 22,
            identity: String::new(),
            fingerprint: String::new(),
            mount_anchor: String::new(),
        }
    }
}
fn jobs() -> R<Vec<Job>> {
    let p = data().join("tasks.json");
    if !p.exists() {
        return Ok(vec![]);
    }
    let v: Vec<Job> = serde_json::from_slice(&fs::read(p).map_err(err)?).map_err(err)?;
    if v.iter().any(|j| !idok(&j.id)) {
        return Err("任务文件损坏".into());
    }
    Ok(v)
}
fn save(v: &[Job]) -> R<()> {
    let p = data().join("tasks.json");
    let t = p.with_extension("new");
    fs::write(&t, serde_json::to_vec_pretty(v).map_err(err)?).map_err(err)?;
    if p.exists() {
        fs::copy(&p, data().join("tasks.previous.json")).map_err(err)?;
    }
    fs::rename(t, p).map_err(err)
}
fn log(j: &Job, action: &str, status: &str, detail: &str) {
    let l = json!({"at":Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),"id":j.id,"name":j.name,"action":action,"status":status,"detail":detail});
    if let Ok(mut f) = OpenOptions::new()
        .append(true)
        .create(true)
        .open(data().join("history.jsonl"))
    {
        let _ = writeln!(f, "{l}");
    }
}
fn logs() -> Vec<Value> {
    fs::read_to_string(data().join("history.jsonl"))
        .unwrap_or_default()
        .lines()
        .rev()
        .filter_map(|l| serde_json::from_str(l).ok())
        .take(300)
        .collect()
}
fn linuxpath(s: &str) -> R<()> {
    if !s.starts_with('/')
        || s.split('/')
            .skip(1)
            .any(|x| x.is_empty() || x == "." || x == "..")
        || s.starts_with("/mnt/")
        || s.chars().any(char::is_control)
    {
        return Err("请填 Linux 绝对路径，例如 /root/workspace，不要使用挂载盘或 ~".into());
    }
    Ok(())
}
#[cfg(windows)]
fn mount(s: &str) -> R<String> {
    local_path(s)?;
    Ok(format!(
        "/mnt/{}/{}",
        s[..1].to_lowercase(),
        s[3..].replace('\\', "/")
    ))
}
fn resolve(p: &Path) -> R<PathBuf> {
    if p.exists() {
        let path = p.canonicalize().map_err(err)?;
        if cfg!(target_os = "linux") {
            return Ok(path);
        }
        return Ok(PathBuf::from(txt(&path).to_lowercase()));
    }
    let parent = p.parent().ok_or("磁盘不可用，请先连接备份盘")?;
    let n = p.file_name().ok_or("路径无效")?;
    let name = if cfg!(target_os = "linux") {
        n.to_os_string()
    } else {
        n.to_string_lossy().to_lowercase().into()
    };
    Ok(resolve(parent)?.join(name))
}
fn overlap(a: &Path, b: &Path) -> R<bool> {
    let a = resolve(a)?;
    let b = resolve(b)?;
    Ok(a.starts_with(&b) || b.starts_with(&a))
}
fn validate(j: &Job) -> R<()> {
    if !idok(&j.id) || j.name.trim().is_empty() || j.name.chars().count() > 60 {
        return Err("请填写 1 至 60 个字的任务名".into());
    }
    storage_path(&j.repo)?;
    if linux(j) && unc(&j.repo) {
        return Err("WSL 目录和 Docker 任务请使用本机盘符仓库".into());
    }
    if j.plain && (!matches!(j.kind.as_str(), "win" | "sftp") || j.keep != 0) {
        return Err("普通文件夹模式仅支持本机和 SFTP 来源，保留份数请设为 0".into());
    }
    if j.keep > 10000 || j.keep == 1 {
        return Err("保留数量应为 0 或 2 至 10000".into());
    }
    if !matches!(j.period.as_str(), "manual" | "daily" | "weekly" | "monthly")
        || chrono::NaiveTime::parse_from_str(&j.time, "%H:%M").is_err()
        || j.time.len() != 5
    {
        return Err("检查计划时间".into());
    }
    if !matches!(
        j.kind.as_str(),
        "win" | "wsl" | "compose" | "export" | "sftp" | "incoming"
    ) {
        return Err("未知任务类型".into());
    }
    if !cfg!(windows) && matches!(j.kind.as_str(), "wsl" | "export") {
        return Err("WSL 任务仅限 Windows".into());
    }
    if j.kind == "incoming" {
        local_path(&j.identity)?;
        if j.period != "manual" || j.enabled {
            return Err("外部仓库仅供恢复".into());
        }
    } else if native(j) {
        storage_path(&j.src)?;
    } else if j.kind == "sftp" {
        validate_remote(j)?;
    } else {
        if j.distro.trim().is_empty()
            || j.distro.starts_with('-')
            || j.distro.contains(['\n', '\r', '\0'])
        {
            return Err("请选择发行版".into());
        }
        if j.kind != "export" {
            linuxpath(&j.src)?
        } else if j.period != "manual" {
            return Err("完整导出仅支持手动执行".into());
        }
    }
    Ok(())
}
fn paths(j: &Job) -> R<()> {
    let dest = Path::new(&j.repo);
    platform::is_online(dest)?;
    #[cfg(unix)]
    platform::check_anchor(dest, &j.mount_anchor)?;
    if !cfg!(feature = "qa") && overlap(dest, &desk()?)? {
        return Err("不能将数据写入桌面恢复密钥目录".into());
    }
    if j.kind == "sftp" && overlap(dest, Path::new(&j.identity))? {
        return Err("SSH 私钥必须放在备份目录之外".into());
    }
    if overlap(dest, &data())? || (!cfg!(feature = "qa") && overlap(dest, &root())?) {
        return Err("仓库不能与程序或密钥目录重叠".into());
    }
    if native(j) {
        let src = Path::new(&j.src);
        if !src.is_dir() {
            return Err("找不到源目录".into());
        }
        if overlap(src, dest)?
            || overlap(src, &data())?
            || (!cfg!(feature = "qa") && resolve(src)?.starts_with(resolve(&desk()?)?))
        {
            return Err("源目录不能与仓库或密钥目录重叠".into());
        }
        if src.join("ext4.vhdx").exists() {
            return Err("请使用 WSL 完整导出，不能直接备份运行中的虚拟磁盘".into());
        }
    }
    Ok(())
}
fn planned(j: &Job) -> bool {
    j.enabled && j.period != "manual"
}
fn update(mut j: Job, remove: bool) -> R<Value> {
    let mut all = jobs()?;
    let fresh = j.id.is_empty();
    if fresh {
        j.id = rid()
    } else if !idok(&j.id) {
        return Err("任务编号错误".into());
    }
    let old = all.iter().find(|x| x.id == j.id).cloned();
    if !fresh && old.is_none() {
        return Err("任务已不存在".into());
    }
    if remove && fresh {
        return Err("未保存的任务".into());
    }
    all.retain(|x| x.id != j.id);
    if !remove {
        if j.kind == "incoming" || old.as_ref().is_some_and(|o| o.kind == "incoming") {
            return Err("外部仓库只能接入和恢复".into());
        }
        validate(&j)?;
        #[cfg(unix)]
        {
            j.mount_anchor = if let Some(prev) = old
                .as_ref()
                .filter(|e| e.repo == j.repo && !e.mount_anchor.is_empty())
            {
                prev.mount_anchor.clone()
            } else {
                platform::anchor(Path::new(&j.repo))
                    .map(|p| txt(&p))
                    .unwrap_or_default()
            };
        }
        if let Some(prev) = &old {
            if (prev.repo != j.repo
                || prev.kind != j.kind
                || prev.src != j.src
                || prev.distro != j.distro
                || prev.host != j.host
                || prev.user != j.user
                || prev.port != j.port
                || prev.plain != j.plain)
                && (key(prev).exists() || prev.plain)
            {
                return Err("此任务的来源、保存方式或位置已固定，请新建任务".into());
            }
        }
        if fresh || j.enabled {
            paths(&j)?;
            for item in &all {
                if overlap(Path::new(&j.repo), Path::new(&item.repo))? {
                    return Err("每个任务要使用互不重叠的专用仓库".into());
                }
            }
            if !key(&j).exists()
                && (!j.plain || fresh)
                && Path::new(&j.repo).exists()
                && fs::read_dir(&j.repo).map_err(err)?.next().is_some()
            {
                return Err("新仓库必须为空，请在目标下新建专用目录".into());
            }
        }
        all.push(j.clone());
    }
    let was = old.as_ref().is_some_and(planned);
    let now = !remove && planned(&j);
    if was || now {
        schedule(&j, !now)?
    }
    if let Err(e) = save(&all) {
        if was || now {
            let _ = schedule(old.as_ref().unwrap_or(&j), !was);
        }
        return Err(e);
    }
    log(
        &j,
        if remove {
            "移除任务"
        } else {
            "保存任务"
        },
        "ok",
        if remove {
            "保留已有快照和密钥"
        } else {
            "任务设置已保存"
        },
    );
    Ok(json!(j))
}
fn native(j: &Job) -> bool {
    j.kind == "win" || (!cfg!(windows) && j.kind == "compose")
}
fn running(j: &Job) -> bool {
    native(j)
        || j.kind == "sftp"
        || distros(true)
            .iter()
            .any(|s| s.eq_ignore_ascii_case(&j.distro))
}
fn linux(j: &Job) -> bool {
    cfg!(windows) && matches!(j.kind.as_str(), "wsl" | "compose")
}
fn restic(j: &Job, op: &str, args: &[String], dest: &str) -> R<String> {
    let mut c = if linux(j) {
        #[cfg(not(windows))]
        return Err("WSL 需要 Windows".into());
        #[cfg(windows)]
        {
            let mut c = proc(system("wsl.exe"));
            c.args([
                "-d",
                &j.distro,
                "--cd",
                "/",
                "--exec",
                "/bin/bash",
                &mount(&txt(&root().join("bin").join("engine.sh")))?,
                op,
                &j.src,
                &mount(&j.repo)?,
                &mount(&txt(&key(j)))?,
                dest,
            ]);
            c
        }
    } else {
        let mut c = proc(platform::helper("restic"));
        let pass = if j.kind == "incoming" {
            j.identity.clone()
        } else {
            txt(&key(j))
        };
        c.args(["--repo", &j.repo, "--password-file", &pass]);
        if j.kind == "incoming" {
            c.arg("--no-lock");
        }
        if op == "win" || (op == "compose" && native(j)) {
            c.current_dir(&j.src);
        }
        if op == "sftp" {
            c.env("BM_REQUEST", serde_json::to_string(j).map_err(err)?);
        }
        c
    };
    for (k, _) in std::env::vars_os() {
        if k.to_string_lossy().starts_with("RESTIC_") {
            c.env_remove(k);
        }
    }
    c.args(args);
    if op == "win" || (op == "compose" && native(j)) {
        c.arg(".");
    }
    if op == "restore" && !linux(j) {
        c.args(["--target", dest, "--verify", "--overwrite", "never"]);
    }
    #[cfg(unix)]
    if op == "compose" {
        return platform::compose(j, &mut c);
    }
    output(&mut c)
}
fn strs(a: &[&str]) -> Vec<String> {
    a.iter().map(|x| x.to_string()).collect()
}
fn init(j: &Job) -> R<()> {
    let repo = Path::new(&j.repo);
    let k = key(j);
    if repo.join("config").is_file() {
        if !k.exists() {
            return Err("缺少恢复密钥，请从离线副本还原".into());
        }
        return Ok(());
    }
    if data().join(format!("{}.ready", j.id)).is_file() {
        return Err("原仓库不在当前路径，已停止以避免在错误磁盘创建副本".into());
    }
    fs::create_dir_all(repo).map_err(err)?;
    if fs::read_dir(repo).map_err(err)?.next().is_some() {
        return Err("目标不是空目录，拒绝初始化".into());
    }
    if !k.exists() {
        platform::create_secret_dir(k.parent().unwrap())?;
        let mut f = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&k)
            .map_err(err)?;
        f.write_all(
            URL_SAFE_NO_PAD
                .encode(rand::random::<[u8; 32]>())
                .as_bytes(),
        )
        .map_err(err)?;
        f.sync_all().map_err(err)?;
    }
    publish_key(j)?;
    restic(j, "init", &strs(&["init"]), "--")?;
    fs::write(data().join(format!("{}.ready", j.id)), b"ok").map_err(err)?;
    Ok(())
}
fn snapshots(j: &Job) -> R<Value> {
    if j.plain {
        return serde_json::from_str(&transfer(j, "list", "")?).map_err(err);
    }
    if !Path::new(&j.repo).join("config").is_file() {
        return Ok(json!([]));
    }
    let s = restic(j, "list", &strs(&["snapshots", "--json"]), "--")?;
    let mut v: Vec<Value> = serde_json::from_str(&s).map_err(err)?;
    v.sort_by(|a, b| b["time"].as_str().cmp(&a["time"].as_str()));
    Ok(json!(v))
}
fn backup(j: &Job) -> R<String> {
    paths(j)?;
    #[cfg(unix)]
    if j.mount_anchor.is_empty() && platform::anchor(Path::new(&j.repo)).is_some() {
        return Err("请先重新保存任务以确认挂载点".into());
    }
    if j.kind == "sftp" {
        transfer(j, "probe", "")?;
    }
    if j.plain {
        return transfer(j, "plain", "");
    }
    init(j)?;
    let mut a = strs(&["backup", "--json", "--quiet", "--tag", &j.id]);
    if j.kind == "sftp" {
        a.extend(strs(&[
            "--stdin-from-command",
            "--stdin-filename",
            "files.tar",
            "--",
            &txt(&platform::helper("backup-transfer")),
            "stream",
        ]));
    } else if j.kind == "export" {
        #[cfg(not(windows))]
        return Err("WSL 需要 Windows".into());
        #[cfg(windows)]
        a.extend(strs(&[
            "--stdin-from-command",
            "--stdin-filename",
            "Ubuntu.tar",
            "--",
            &txt(&system("wsl.exe")),
            "--export",
            &j.distro,
            "-",
            "--format",
            "tar",
        ]));
    } else {
        for item in j
            .excludes
            .split(['\n', ',', '，'])
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            a.extend(strs(&["--exclude", item]));
        }
        if j.kind == "win" {
            a.extend(strs(&[
                "--iexclude",
                "*.vhdx",
                "--iexclude",
                "*.vhd",
                "--iexclude",
                "备份恢复密钥",
            ]))
        }
    }
    let result = restic(j, &j.kind, &a, "--")?;
    let row = result
        .lines()
        .filter_map(|s| serde_json::from_str::<Value>(s).ok())
        .find(|s| s["message_type"] == "summary")
        .ok_or("引擎未返回快照摘要，请检查历史")?;
    let id = row["snapshot_id"].as_str().ok_or("无快照 ID")?;
    let mut msg = format!(
        "快照 {} · {} 个文件 · 新增 {:.2} MiB",
        &id[..8],
        row["total_files_processed"],
        row["data_added_packed"].as_u64().unwrap_or(0) as f64 / 1048576.
    );
    if j.keep > 1 {
        let k = j.keep.to_string();
        if let Err(e) = restic(
            j,
            "forget",
            &strs(&[
                "forget",
                "--tag",
                &j.id,
                "--group-by",
                "tags",
                "--keep-last",
                &k,
                "--prune",
            ]),
            "--",
        ) {
            msg.push_str(&format!("，清理未完成：{e}"));
        }
    }
    Ok(msg)
}
fn run(j: &Job, op: &str, x: &Value) -> R<Value> {
    validate(j)?;
    let action = match op {
        "backup" => "备份",
        "restore" => "恢复",
        "check" => "校验",
        _ => "快照",
    };
    if j.kind == "incoming" && op == "backup" {
        return Err("外部仓库仅供恢复".into());
    }
    if (op == "backup" || linux(j)) && !running(j) {
        let msg = "发行版未运行，已跳过。请先手动打开 Ubuntu";
        if op != "snapshots" {
            log(j, action, "skip", msg)
        }
        return Err(msg.into());
    }
    if op == "snapshots" {
        return snapshots(j);
    }
    let res = (|| -> R<String> {
        match op {
            "backup" => backup(j),
            "check" if j.plain => transfer(j, "verify", ""),
            "check" => {
                restic(j, "check", &strs(&["check", "--read-data"]), "--")?;
                Ok("已验证仓库结构和全部备份数据".into())
            }
            "restore" if j.plain => Err("普通文件夹请直接打开并复制需要的文件".into()),
            "restore" => {
                let id = x["snapshot"].as_str().unwrap_or_default();
                if id.len() != 64 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return Err("无效快照".into());
                }
                let base = x["target"].as_str().unwrap_or_default();
                let suffix = format!(
                    "Restore-{}-{}",
                    Local::now().format("%Y%m%d-%H%M%S"),
                    &rid()[..6]
                );
                let folder = if linux(j) {
                    linuxpath(base)?;
                    if base == j.src || base.starts_with(&format!("{}/", j.src)) {
                        return Err("请在源目录之外恢复".into());
                    }
                    format!("{base}/{suffix}")
                } else {
                    storage_path(base)?;
                    platform::is_online(Path::new(base))?;
                    if overlap(base.as_ref(), j.repo.as_ref())?
                        || (native(j) && overlap(base.as_ref(), j.src.as_ref())?)
                    {
                        return Err("请选择与源目录和仓库分开的恢复位置".into());
                    }
                    let dir = Path::new(base).join(suffix);
                    fs::create_dir_all(base).map_err(err)?;
                    fs::create_dir(&dir).map_err(err)?;
                    txt(&dir)
                };
                restic(j, "restore", &strs(&["restore", id]), &folder)?;
                if j.kind == "sftp" {
                    transfer(j, "extract", &folder)?;
                    fs::remove_file(Path::new(&folder).join("files.tar")).map_err(err)?;
                }
                Ok(format!("已恢复并校验：{folder}"))
            }
            _ => Err("不支持的操作".into()),
        }
    })();
    match res {
        Ok(s) => {
            log(j, action, "ok", &s);
            Ok(json!(s))
        }
        Err(e) => {
            log(j, action, "error", &e);
            Err(e)
        }
    }
}
include!("app.rs");
include!("test.rs");
