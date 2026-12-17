fn unc(s: &str) -> bool {
    s.starts_with(r"\\")
}
fn storage_path(s: &str) -> R<()> {
    if !unc(s) {
        return winpath(s);
    }
    let parts: Vec<_> = s[2..].split('\\').collect();
    if parts.len() < 3
        || parts[0].eq_ignore_ascii_case("wsl$")
        || parts[0].eq_ignore_ascii_case("wsl.localhost")
        || !parts[0]
            .chars()
            .all(|x| x.is_ascii_alphanumeric() || ".-_".contains(x))
        || parts[0].starts_with('.')
        || parts.iter().any(|v| {
            v.is_empty()
                || v.ends_with(['.', ' '])
                || v.contains(['<', '>', '"', ':', '|', '?', '*', '/'])
                || v.chars().any(char::is_control)
        })
    {
        return Err(r"请使用 \\NAS\共享名\子目录，先在 Windows 资源管理器连接共享".into());
    }
    Ok(())
}
fn validate_remote(j: &Job) -> R<()> {
    let ip = j
        .host
        .parse::<std::net::Ipv4Addr>()
        .map_err(|_| "请输入局域网 IPv4 地址")?;
    if !(ip.is_private() || ip.is_loopback())
        || j.port == 0
        || j.user.is_empty()
        || j.user.chars().any(char::is_control)
    {
        return Err("请检查局域网 IP、SSH 端口和用户名".into());
    }
    if !j.src.starts_with('/')
        || j.src.contains(['\\', '\0', '\n', '\r'])
        || j.src
            .split('/')
            .skip(1)
            .any(|c| c == "" || c == "." || c == "..")
    {
        return Err(
            "请填写 SFTP 绝对路径，如 /Users/me/Documents 或 /D:/Projects，不带末尾斜杠".into(),
        );
    }
    winpath(&j.identity)?;
    if j.fingerprint.len() != 50 || !j.fingerprint.starts_with("SHA256:") {
        return Err("请填写对端 Ed25519 主机指纹，包含 SHA256: 前缀".into());
    }
    Ok(())
}
fn transfer(j: &Job, op: &str, folder: &str) -> R<String> {
    let mut req = json!(j);
    req["folder"] = json!(folder);
    let exe = root().join("bin/backup-transfer.exe");
    if !exe.is_file() {
        return Err("缺少 bin/backup-transfer.exe，请重新解压完整程序".into());
    }
    output(proc(exe).env("BM_REQUEST", req.to_string()).arg(op))
}
// Existing repositories produced by a sender stay read-only in the manager.
// Store the local password-file path, never its contents.
fn incoming(x: &Value) -> R<Value> {
    let mut j = Job::default();
    j.kind = "incoming".into();
    j.id = rid();
    j.name = x["name"].as_str().unwrap_or("").to_owned();
    j.repo = x["repo"].as_str().unwrap_or("").to_owned();
    j.identity = x["identity"].as_str().unwrap_or("").to_owned();
    j.enabled = false;
    validate(&j)?;
    if !Path::new(&j.repo).join("config").is_file() {
        return Err("请选择含 config 的 Restic 仓库根目录".into());
    }
    if overlap(j.repo.as_ref(), j.identity.as_ref())? {
        return Err("密码文件必须单独存放".into());
    }
    let mut all = jobs()?;
    for prev in &all {
        if prev.repo.eq_ignore_ascii_case(&j.repo) {
            return Err("此仓库已接入".into());
        }
    }
    let rows = snapshots(&j)?;
    if rows.as_array().is_none_or(|a| a.is_empty()) {
        return Err("校验失败或仓库没有快照".into());
    }
    let id = j.id.clone();
    log(
        &j,
        "接收仓库",
        "ok",
        "仅允许查看、校验和恢复，保留本机密码文件路径",
    );
    all.push(j);
    save(&all)?;
    Ok(json!(id))
}
fn show_plain(j: &Job, s: &str) -> R<Value> {
    if !j.plain
        || s.len() != 26
        || !s
            .bytes()
            .all(|x| x.is_ascii_alphanumeric() || x == b'-' || x == b'_')
    {
        return Err("无效的日期目录".into());
    }
    let p = Path::new(&j.repo).join(s);
    if !resolve(&p)?.starts_with(resolve(Path::new(&j.repo))?)
        || !p.join(".backupmanager-index.json").is_file()
    {
        return Err("此目录不存在或未完成".into());
    }
    proc(Path::new(&std::env::var_os("SystemRoot").unwrap()).join("explorer.exe"))
        .arg(p)
        .spawn()
        .map_err(err)?;
    Ok(Value::Null)
}
