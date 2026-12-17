use std::os::windows::ffi::OsStrExt;
#[link(name = "kernel32")]
extern "system" {
    fn GetDiskFreeSpaceExW(
        path: *const u16,
        avail: *mut u64,
        total: *mut u64,
        free: *mut u64,
    ) -> i32;
}
fn disk(s: &str) -> Value {
    if !s.is_ascii() || s.len() != 1 || !s.as_bytes()[0].is_ascii_alphabetic() {
        return Value::Null;
    }
    let path = format!("{}:\\", s.to_uppercase());
    let z: Vec<u16> = std::ffi::OsStr::new(&path)
        .encode_wide()
        .chain([0])
        .collect();
    let (mut a, mut b, mut c) = (0, 0, 0);
    if unsafe { GetDiskFreeSpaceExW(z.as_ptr(), &mut a, &mut b, &mut c) } == 0 {
        return Value::Null;
    }
    json!({"free":a,"total":b,"path":path})
}
fn action(op: &str, x: Value) -> R<Value> {
    #[cfg(feature = "qa")]
    if op == "qaReport" {
        fs::write(root().join("ui-result.json"), x.to_string()).map_err(err)?;
        std::process::exit(0)
    }
    let id = x["id"].as_str().unwrap_or("");
    match op {
        "probe" => {
            let j: Job = serde_json::from_value(x).map_err(err)?;
            if j.kind != "sftp" {
                return Err("需要 SFTP 来源".into());
            }
            validate_remote(&j)?;
            return Ok(json!(transfer(&j, "probe", "")?));
        }
        "state" => {
            let v = jobs()?;
            let drive = x["drive"].as_str().unwrap_or("E");
            let k = data().join("Keys");
            let keyed: Vec<_> = v
                .iter()
                .filter(|j| key(j).is_file())
                .map(|j| j.id.clone())
                .collect();
            return Ok(
                json!({"tasks":v,"logs":logs(),"disk":disk(drive),"distros":distros(false),"running":distros(true),"data":txt(&data()),"keydir":txt(&k),"keys":keyed,"engine":root().join("bin/restic.exe").exists()&&root().join("bin/restic-linux").exists()&&root().join("bin/backup-transfer.exe").exists()}),
            );
        }
        "pick" => {
            let s=output(&mut ps("Add-Type -AssemblyName System.Windows.Forms; $d=New-Object System.Windows.Forms.FolderBrowserDialog;$d.Description='Backup Manager';$d.ShowNewFolderButton=$true;$f=New-Object System.Windows.Forms.Form;$f.TopMost=$true;$f.ShowInTaskbar=$false;$f.Opacity=0;$f.Show();if($d.ShowDialog($f) -eq 'OK'){[Console]::Write($d.SelectedPath)};$f.Dispose();$d.Dispose()"))?;
            return Ok(json!(s.trim_end_matches(['\r', '\n'])));
        }
        "open" => {
            let p = if id == "program" {
                root()
            } else if id == "keys" {
                desk()?
            } else if id == "data" {
                data()
            } else if id == "entry" {
                PathBuf::from(r"E:\BackupManager")
            } else {
                PathBuf::from(
                    jobs()?
                        .iter()
                        .find(|j| j.id == id)
                        .ok_or("找不到任务")?
                        .repo
                        .clone(),
                )
            };
            if !p.is_dir() {
                return Err("文件夹尚未创建".into());
            }
            proc(Path::new(&std::env::var_os("SystemRoot").unwrap()).join("explorer.exe"))
                .arg(p)
                .spawn()
                .map_err(err)?;
            return Ok(Value::Null);
        }
        _ => (),
    }
    let _lock = lock()?;
    if op == "incoming" {
        return incoming(&x);
    }
    if op == "reconnect" {
        return reconnect(&x);
    }
    if op == "save" {
        return update(serde_json::from_value(x).map_err(err)?, false);
    }
    let all = jobs()?;
    let job = all.iter().find(|j| j.id == id).ok_or("任务不存在")?;
    if op == "showplain" {
        return show_plain(job, x["snapshot"].as_str().unwrap_or(""));
    }
    if op == "keycopy" {
        if job.plain {
            return Err("普通文件夹没有恢复密码".into());
        }
        let p = publish_key(job)?;
        proc(Path::new(&std::env::var_os("SystemRoot").unwrap()).join("explorer.exe"))
            .arg(p)
            .spawn()
            .map_err(err)?;
        return Ok(json!("已保存桌面密码副本"));
    }
    if op == "remove" {
        return update(job.clone(), true);
    }
    run(job, op, &x)
}
#[tauri::command]
async fn invoke_task(op: String, x: Value) -> R<Value> {
    tauri::async_runtime::spawn_blocking(move || {
        let protect = matches!(
            op.as_str(),
            "backup"
                | "restore"
                | "check"
                | "save"
                | "remove"
                | "reconnect"
                | "keycopy"
                | "incoming"
        );
        if protect {
            ACTIVE.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        }
        let result = action(&op, x);
        if protect {
            ACTIVE.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
        }
        result
    })
    .await
    .map_err(err)?
}
static ACTIVE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
fn scheduled(id: &str) -> R<()> {
    if !idok(id) {
        return Err("错误任务编号".into());
    }
    let j = jobs()?.into_iter().find(|j| j.id == id).ok_or("没有任务")?;
    if !planned(&j) {
        return Ok(());
    }
    if j.period == "monthly" && chrono::Datelike::day(&Local::now()) != 1 {
        return Ok(());
    }
    // Tasks scheduled at the same time wait for one another.
    let mut waits = 0;
    let _lock = loop {
        match lock() {
            Ok(f) => break f,
            Err(e) if waits >= 360 => {
                log(&j, "备份", "skip", "另一个任务仍未完成");
                return Err(e);
            }
            Err(_) => {
                std::thread::sleep(Duration::from_secs(5));
                waits += 1;
            }
        }
    };
    let current = jobs()?
        .into_iter()
        .find(|v| v.id == id)
        .ok_or("任务已移除")?;
    if planned(&current) {
        run(&current, "backup", &Value::Null)?;
    }
    Ok(())
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    if args.len() == 3 && args[1] == "--job" {
        std::process::exit(if scheduled(&args[2]).is_ok() { 0 } else { 1 })
    }
    #[cfg(feature = "qa")]
    if args.get(1).map(String::as_str) == Some("--test-lan") {
        let r = lan_smoke();
        fs::write(root().join("lan-result.txt"), format!("{:?}", r)).unwrap();
        std::process::exit(if r.is_ok() { 0 } else { 1 })
    }
    #[cfg(feature = "qa")]
    if args.get(1).map(String::as_str) == Some("--test") {
        let r = smoke();
        fs::write(root().join("qa-result.txt"), format!("{:?}", r)).unwrap();
        std::process::exit(if r.is_ok() { 0 } else { 1 })
    }
    let builder = tauri::Builder::default();
    #[cfg(feature = "qa")]
    let builder = if args.get(1).map(String::as_str) == Some("--ui-test") {
        builder.on_page_load(|v, p| {
            if p.event() == tauri::webview::PageLoadEvent::Finished {
                let _ = v.eval(include_str!("../uitest.js"));
            }
        })
    } else {
        builder
    };
    builder
        .invoke_handler(tauri::generate_handler![invoke_task])
        .on_window_event(|w, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if ACTIVE.load(std::sync::atomic::Ordering::SeqCst) > 0 {
                    use tauri::Manager;
                    if let Some(v) = w.get_webview_window("main") {
                        let _ = v.eval("window.warnClose && window.warnClose()");
                    }
                    api.prevent_close()
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("Backup Manager");
}
