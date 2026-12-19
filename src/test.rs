#[cfg(all(windows, feature = "qa"))]
fn lan_smoke() -> R<()> {
    if !txt(&root()).ends_with("app") {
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
        if rows["rows"].as_array().unwrap().len() != 2 {
            return Err(format!("snapshot count {n}"));
        }
        action("check", arg.clone())?;
        if !j.plain {
            let result = action(
                "restore",
                json!({"id":id,"target":txt(&d.join("out")),"snapshot":rows["rows"][0]["id"]}),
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
                json!({"id":imported,"snapshot":rows["rows"][0]["id"],"target":txt(&d.join("imported"))}),
            )?;
            action("remove", incoming)?;
        }
    }
    Ok(())
}
#[cfg(all(windows, feature = "qa"))]
fn smoke() -> R<()> {
    let d = root().join("test-data");
    let fixture = std::env::var("BM_TEST_FIXTURE")
        .map_err(|_| "Set BM_TEST_FIXTURE to an isolated WSL test folder")?;
    linuxpath(&fixture)?;
    let distro = std::env::var("BM_TEST_DISTRO").unwrap_or_else(|_| "Ubuntu".into());
    if !txt(&data()).contains("sandbox-qa") || !txt(&root()).ends_with("app") {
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
                format!("{fixture}/测试 源")
            } else {
                format!("{fixture}/docker")
            };
        }
        let v = action("save", json!(j))?;
        let id = v["id"].as_str().unwrap().to_string();
        j.id = id.clone();
        let arg = json!({"id":id});
        entry(&format!("start {typ} {id}"));
        entry(&action("backup", arg.clone())?.to_string());
        let snaps = action("snapshots", arg.clone())?;
        let sn = snaps["rows"][0]["id"].as_str().ok_or("snapshot failed")?;
        if typ == "win" {
            fs::write(src.join("文件 a.txt"), "v2——modified").map_err(err)?;
            entry(&action("backup", arg.clone())?.to_string());
            if action("snapshots", arg.clone())?["rows"].as_array().unwrap().len() != 2 {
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
            format!("{fixture}/restore-{area}{typ}")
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
        action("remove", arg)?;
        if typ == "win" {
            let id2 = action("reconnect", json!({"folder":txt(&desk()?.join(&id))}))?;
            if id2 != id
                || action("snapshots", json!({"id":id}))?["rows"]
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

#[cfg(feature = "qa")]
fn smoke_local() -> R<()> {
    smoke_language(false)?;
    smoke_language(true)
}
#[cfg(feature = "qa")]
fn smoke_language(english: bool) -> R<()> {
    let action = |op: &str, x: Value| display_result(op, crate::action(op, x), english);
    let expected_error = if english {
        "Task not found."
    } else {
        "任务不存在"
    };
    if action("check", json!({"id":"missing"})).unwrap_err() != expected_error {
        return Err("incorrect error language".into());
    }
    {
        let _held = lock()?;
        let expected = if english {
            "Another operation is running. Try again later."
        } else {
            "已有操作正在运行，稍后重试"
        };
        if action("snapshots", json!({"id":"missing"})).unwrap_err() != expected {
            return Err("snapshot read bypassed the task lock".into());
        }
    }
    let base = root().join("fixture").join(rid());
    let source = base.join("中文 Files");
    fs::create_dir_all(&source).map_err(err)?;
    let file = source.join("sample.txt");
    let target = base.join("storage");
    fs::create_dir_all(&target).map_err(err)?;
    action("setbase", json!({"path":txt(&target)}))?;
    let state = action("state", json!({}))?;
    if state["base"] != txt(&target) || state["engine"] != true || state["disk"].is_null() {
        return Err(format!("Missing storage or engine {}", state["platform"]));
    }
    for plain in [false, true] {
        let j = Job {
            src: txt(&source),
            repo: txt(&target.join(if plain { "open" } else { "encrypted" })),
            name: "Smoke".into(),
            plain,
            ..Default::default()
        };
        fs::write(&file, "v1").map_err(err)?;
        let saved = action("save", json!(j))?;
        let arg = json!({"id":saved["id"]});
        action("backup", arg.clone())?;
        let rows = action("snapshots", arg.clone())?;
        let first = rows["rows"][0]["id"].as_str().ok_or("no initial snapshot")?;
        fs::write(&file, "second change").map_err(err)?;
        action("backup", arg.clone())?;
        action("check", arg.clone())?;
        if action("snapshots", arg.clone())?["rows"].as_array().unwrap().len() != 2 {
            return Err("snapshot count".into());
        }
        let path = if plain {
            Path::new(&j.repo).join(first)
        } else {
            let res = action(
                "restore",
                json!({"id":saved["id"],"snapshot":first,"target":txt(&base.join("restore"))}),
            )?;
            let prefix = if english {
                "Restored and verified in "
            } else {
                "已恢复并校验："
            };
            PathBuf::from(
                res.as_str()
                    .unwrap()
                    .strip_prefix(prefix)
                    .ok_or("incorrect restore language")?,
            )
        };
        if fs::read_to_string(path.join("sample.txt")).map_err(err)? != "v1"
            || fs::read_to_string(&file).map_err(err)? != "second change"
        {
            return Err("restored bytes".into());
        }
        action("remove", arg.clone())?;
        if !plain {
            let folder = desk()?.join(saved["id"].as_str().unwrap());
            action("reconnect", json!({"folder":txt(&folder)}))?;
            if action("snapshots", arg.clone())?["rows"].as_array().unwrap().len() != 2 {
                return Err("reconnect".into());
            }
            action("remove", arg)?;
        }
    }
    Ok(())
}
#[cfg(test)]
mod portability {
    use super::*;
    #[test]
    fn paths() {
        if cfg!(windows) {
            for p in [
                r"D:\中文 文件\Projects",
                r"F:\Backups",
                r"\\nas\share\first",
            ] {
                storage_path(p).unwrap()
            }
            for p in [r"Z:", r"E:\..\data", r"\\.\pipe\name", "a/b"] {
                assert!(storage_path(p).is_err())
            }
        } else {
            for p in [
                "/home/me/资料",
                "/Volumes/Work Files/A",
                "/mnt/share/foo",
                "/var/tmp/Test:2",
            ] {
                storage_path(p).unwrap()
            }
            for p in ["relative", "/", "/var/../tmp", r"C:\Backup"] {
                assert!(storage_path(p).is_err())
            }
        }
    }
    #[test]
    fn unavailable_repository_never_reports_an_empty_history() {
        // An executable is a file. No repository, network or fixture is needed.
        let job = Job {
            kind: "incoming".into(),
            repo: txt(&std::env::current_exe().unwrap()),
            ..Job::default()
        };
        let error = snapshots(&job, 1).unwrap_err();
        assert!(error.contains("仓库配置"));
        assert!(messages::english(&error).contains("repository configuration"));
    }
    #[test]
    fn legacy_tasks() {
        let j: Job =
            serde_json::from_str(r#"{"kind":"win","name":"example","period":"manual"}"#).unwrap();
        assert!(j.mount_anchor.is_empty());
        assert!(!j.plain);
    }
}
