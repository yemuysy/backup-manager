fn desk() -> R<PathBuf> {
    #[cfg(feature = "qa")]
    let p = data().join("Desktop");
    #[cfg(not(feature = "qa"))]
    let p = platform::desktop();
    if !p.is_absolute() {
        return Err("无法定位桌面".into());
    }
    Ok(p.join("备份恢复密钥"))
}
fn publish_key(j: &Job) -> R<PathBuf> {
    let d = desk()?;
    platform::create_secret_dir(&d)?;
    if !cfg!(feature = "qa")
        && (overlap(&d, Path::new(&j.repo))?
            || d.symlink_metadata().map_err(err)?.file_type().is_symlink())
    {
        return Err("密钥目录不能链接到仓库".into());
    }
    let dir = d.join(&j.id);
    platform::create_secret_dir(&dir)?;
    let key_path = dir.join("恢复密码.txt");
    let b = fs::read(key(j)).map_err(err)?;
    if key_path.exists() {
        if fs::read(&key_path).map_err(err)? != b {
            return Err("桌面密码副本不一致，已停止，请核对密钥".into());
        }
    } else {
        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&key_path)
            .map_err(err)?;
        f.write_all(&b).map_err(err)?;
    }
    fs::write(
        dir.join("任务.json"),
        serde_json::to_vec_pretty(j).map_err(err)?,
    )
    .map_err(err)?;
    let file=format!("Task  {0}\r\nRepository  {1}\r\nPassword file  恢复密码.txt\r\n\r\nThis folder contains a plaintext recovery password. Keep the entire folder offline and separate from the repository. Never share it. After reinstalling, choose Snapshots → Reconnect and select this folder.\r\n\r\n任务名称　{0}\r\n仓库目录　{1}\r\n恢复密码　同一文件夹内的 恢复密码.txt\r\n\r\n这个目录包含明文恢复密码，请整体离线保存，不要发送给别人。重装后使用「历史快照 → 接入已有仓库」，选中这个目录。\r\n",j.name,j.repo);
    fs::write(dir.join("说明.txt"), file).map_err(err)?;
    Ok(dir)
}
fn reconnect(x: &Value) -> R<Value> {
    let path = x["folder"].as_str().ok_or("选择密钥子目录")?;
    local_path(path)?;
    let dir = Path::new(path);
    let mut j: Job = serde_json::from_slice(
        &fs::read(dir.join("任务.json"))
            .map_err(|_| "请选中包含 任务.json 和 恢复密码.txt 的文件夹")?,
    )
    .map_err(err)?;
    j.period = "manual".into();
    j.enabled = false;
    j.mount_anchor.clear();
    j.keep = 0;
    if let Some(repo) = x["repo"].as_str().filter(|s| !s.is_empty()) {
        j.repo = repo.into()
    }
    if let Some(d) = x["distro"].as_str().filter(|s| !s.is_empty()) {
        j.distro = d.into()
    }
    validate(&j)?;
    if j.plain || j.kind == "incoming" {
        return Err("请选择加密任务密钥".into());
    }
    let mut all = jobs()?;
    if all
        .iter()
        .any(|o| o.id == j.id || o.repo.eq_ignore_ascii_case(&j.repo))
    {
        return Err("同一任务已存在".into());
    }
    if !Path::new(&j.repo).join("config").is_file() {
        return Err("仓库未找到，请选择仓库现在所在的文件夹".into());
    }
    let b = fs::read(dir.join("恢复密码.txt")).map_err(err)?;
    if b.len() != 43
        || !b
            .iter()
            .all(|c| c.is_ascii_alphanumeric() || *c == b'-' || *c == b'_')
    {
        return Err("恢复密码文件不正确".into());
    }
    let mut verify = proc(platform::helper("restic"));
    for (k, _) in std::env::vars_os() {
        if k.to_string_lossy().starts_with("RESTIC_") {
            verify.env_remove(k);
        }
    }
    let list = output(verify.args([
        "--repo",
        &j.repo,
        "--password-file",
        &txt(&dir.join("恢复密码.txt")),
        "--no-lock",
        "snapshots",
        "--json",
        "--tag",
        &j.id,
    ]))?;
    let records: Vec<Value> = serde_json::from_str(&list).map_err(err)?;
    if records.is_empty() {
        return Err("没有与这份任务配置匹配的快照".into());
    }
    let k = key(&j);
    platform::create_secret_dir(k.parent().unwrap())?;
    if k.exists() {
        if fs::read(&k).map_err(err)? != b {
            return Err("本机已有同编号的不同密钥，未覆盖".into());
        }
    } else {
        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&k)
            .map_err(err)?;
        f.write_all(&b).map_err(err)?;
    }
    let id = j.id.clone();
    fs::write(data().join(format!("{}.ready", id)), b"ok").map_err(err)?;
    all.push(j);
    save(&all)?;
    Ok(json!(id))
}
