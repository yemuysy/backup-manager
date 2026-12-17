#[cfg(feature = "qa")]
fn lan_smoke() -> R<()> {
    if !txt(&root()).contains("work\\app") {
        return Err("test location".into());
    }
    let d = root().join("test-data").join(rid());
    fs::create_dir_all(&d).map_err(err)?;
    let info = fs::read_to_string(root().join("bridge")).map_err(err)?;
    let params: Vec<_> = info.lines().collect();
    let mut j = Job::default();
    j.kind = "sftp".into();
    j.name = "远程样例".into();
    j.src = "/Users/test/项目".into();
    j.host = "127.0.0.1".into();
    j.port = params[0].parse().map_err(err)?;
    j.fingerprint = params[1].into();
    j.user = "test".into();
    j.identity = params[2].into();
    action("probe", json!(j))?;
    for n in 0..3 {
        j.id = "".into();
        j.repo = txt(&d.join(format!("存档 {n}")));
        j.plain = n != 0;
        if n == 2 {
            j.kind = "win".into();
            j.src = txt(&d.join("本机"));
            fs::create_dir_all(&j.src).map_err(err)?;
            fs::write(Path::new(&j.src).join("abc.txt"), "local").map_err(err)?;
        }
        let saved = action("save", json!(j))?;
        let id = saved["id"].as_str().unwrap();
        let arg = json!({"id":id});
        action("backup", arg.clone())?;
        action("backup", arg.clone())?;
        let rows = action("snapshots", arg.clone())?;
        if rows.as_array().unwrap().len() != 2 {
            return Err(format!("snapshot count {n}"));
        }
        action("check", arg.clone())?;
        if !j.plain {
            let result = action(
                "restore",
                json!({"id":id,"target":txt(&d.join("out")),"snapshot":rows[0]["id"]}),
            )?;
            let folder = result.as_str().unwrap().split('：').last().unwrap();
            if fs::read_to_string(Path::new(folder).join("files/目录/hello.txt")).map_err(err)?
                != "ok"
            {
                return Err("restore content".into());
            }
        } else if data().join("Keys").join(format!("{id}.txt")).exists() {
            return Err("plain generated a key".into());
        }
        action("remove", arg)?;
        if n == 0 {
            let source = key(&serde_json::from_value(saved.clone()).map_err(err)?);
            let imported = action(
                "incoming",
                json!({"name":"异机测试","repo":j.repo,"identity":txt(&source)}),
            )?;
            let incoming = json!({"id":imported});
            if action("backup", incoming.clone()).is_ok() {
                return Err("external should reject backup".into());
            }
            action("check", incoming.clone())?;
            action(
                "restore",
                json!({"id":imported,"snapshot":rows[0]["id"],"target":txt(&d.join("imported"))}),
            )?;
            action("remove", incoming)?;
        }
    }
    Ok(())
}
#[cfg(feature = "qa")]
fn smoke() -> R<()> {
    let d = root().join("test-data");
    let distro = std::env::var("BM_TEST_DISTRO").unwrap_or_else(|_| "Ubuntu".into());
    if !txt(&data()).contains("sandbox-qa") || !txt(&root()).contains("work\\app") {
        return Err("test guard".into());
    }
    fs::create_dir_all(&d).map_err(err)?;
    let entry = |s: &str| {
        let mut f = OpenOptions::new()
            .append(true)
            .create(true)
            .open(root().join("test-status.txt"))
            .unwrap();
        writeln!(f, "{s}").unwrap();
    };
    let area = rid();
    for typ in ["win", "wsl", "compose"] {
        let mut j = Job::default();
        j.kind = typ.into();
        j.name = format!("检查 {typ}");
        j.distro = distro.clone();
        let src = d.join(format!("中文 source {area}{typ}"));
        let dest = d.join(format!("恢复 {area}{typ}"));
        j.repo = txt(&d.join(format!("仓库 test {area}{typ}")));
        if typ == "win" {
            fs::create_dir_all(src.join("node_modules")).map_err(err)?;
            fs::write(src.join("文件 a.txt"), "v1").map_err(err)?;
            fs::write(src.join("node_modules/junk"), "no").map_err(err)?;
            j.src = txt(&src);
            j.excludes = "node_modules".into();
        } else {
            j.src = if typ == "wsl" {
                "/root/workspace/playground/backup-manager/qa/测试 源".into()
            } else {
                "/root/workspace/playground/backup-manager/qa/docker".into()
            };
        }
        let v = action("save", json!(j))?;
        let id = v["id"].as_str().unwrap().to_string();
        j.id = id.clone();
        let arg = json!({"id":id});
        entry(&format!("start {typ} {id}"));
        entry(&action("backup", arg.clone())?.to_string());
        let snaps = action("snapshots", arg.clone())?;
        let sn = snaps[0]["id"].as_str().ok_or("snapshot failed")?;
        if typ == "win" {
            fs::write(src.join("文件 a.txt"), "v2——modified").map_err(err)?;
            entry(&action("backup", arg.clone())?.to_string());
            if action("snapshots", arg.clone())?.as_array().unwrap().len() != 2 {
                return Err("no 2nd snapshot".into());
            }
            let k = key(&j);
            let original = fs::read(&k).map_err(err)?;
            fs::write(&k, "wrong-test-key").map_err(err)?;
            let bad = action("snapshots", arg.clone());
            fs::write(&k, original).map_err(err)?;
            if bad.is_ok() {
                return Err("wrong key accepted".into());
            }
            entry("wrong key rejected");
            let mut badjob = j.clone();
            badjob.id = "".into();
            badjob.repo = txt(&src.join("bad"));
            if action("save", json!(badjob)).is_ok() {
                return Err("bad path accepted".into());
            }
            entry("recursive path rejected");
        }
        entry(&action("check", arg.clone())?.to_string());
        let target = if typ == "win" {
            txt(&dest)
        } else {
            format!("/root/workspace/playground/backup-manager/qa/restore-{area}{typ}")
        };
        let result = action("restore", json!({"id":id,"snapshot":sn,"target":target}))?;
        entry(&result.to_string());
        let folder = result.as_str().unwrap().split('：').last().unwrap();
        if typ == "win" {
            if fs::read_to_string(Path::new(folder).join("文件 a.txt")).map_err(err)? != "v1"
                || Path::new(folder).join("node_modules/junk").exists()
            {
                return Err("restore mismatch".into());
            }
            if fs::read_to_string(src.join("文件 a.txt")).map_err(err)? != "v2——modified" {
                return Err("source changed".into());
            }
        } else {
            let val = output(proc(system("wsl.exe")).args([
                "-d",
                &distro,
                "--exec",
                "cat",
                &format!("{folder}/test.txt"),
            ]))?;
            if val.trim() != "sample" {
                return Err("WSL data mismatch".into());
            }
        }
        entry(&format!("{typ} verified"));
        if typ != "wsl" {
            action("remove", arg)?;
        }
        if typ == "win" {
            let id2 = action("reconnect", json!({"folder":txt(&desk()?.join(&id))}))?;
            if id2 != id
                || action("snapshots", json!({"id":id}))?
                    .as_array()
                    .unwrap()
                    .len()
                    != 2
            {
                return Err("reconnect failed".into());
            }
            action("remove", json!({"id":id}))?;
            entry("reconnected");
        }
    }
    Ok(())
}
