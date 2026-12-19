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
        "preferences" => {
            let base = platform::base();
            return Ok(json!({"base":txt(&base),"disk":platform::disk(&base)}));
        }
        "state" => {
            let v = jobs()?;
            let logs = history::logs(&data().join("history.jsonl"));
            let log_error = logs.as_ref().err().map(err);
            let base = platform::base();
            let k = data().join("Keys");
            let keyed: Vec<_> = v
                .iter()
                .filter(|j| key(j).is_file())
                .map(|j| j.id.clone())
                .collect();
            return Ok(
                json!({"tasks":v,"logs":logs.unwrap_or_default(),"logError":log_error,"disk":platform::disk(&base),"base":txt(&base),"separator":std::path::MAIN_SEPARATOR.to_string(),"platform":platform::NAME,"home":txt(&platform::home()),"desktop":txt(&desk()?),"distros":distros(false),"running":distros(true),"data":txt(&data()),"keydir":txt(&k),"keys":keyed,"engine":platform::helper("restic").is_file()&&platform::helper("backup-transfer").is_file()}),
            );
        }
        "pick" => {
            let d = rfd::FileDialog::new();
            let p = if x["file"] == true {
                d.pick_file()
            } else {
                d.pick_folder()
            };
            return Ok(json!(p.as_deref().map(txt).unwrap_or_default()));
        }
        "open" => {
            let p = if id == "program" {
                root()
            } else if id == "keys" {
                desk()?
            } else if id == "data" {
                data()
            } else if id == "entry" {
                platform::base()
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
            platform::open_dir(&p)?;
            return Ok(Value::Null);
        }
        _ => (),
    }
    let _lock = lock()?;
    if op == "setbase" {
        platform::configure(x["path"].as_str().ok_or("请选择默认目录")?)?;
        return Ok(Value::Null);
    }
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
        platform::open_dir(&p)?;
        return Ok(json!("已保存桌面密码副本"));
    }
    if op == "remove" {
        return update(job.clone(), true);
    }
    run(job, op, &x)
}
#[tauri::command]
fn settings_event(window: tauri::WebviewWindow, close: bool) -> R<()> {
    use tauri::Manager;
    if window.label() != "settings" {
        return Err("不支持的操作".into());
    }
    if close {
        return window.close().map_err(err);
    }
    if let Some(main) = window.get_webview_window("main") {
        main.eval("window.refreshPreferences?.()").map_err(err)?;
    }
    Ok(())
}

#[tauri::command]
fn set_language(window: tauri::WebviewWindow, language: String) -> R<()> {
    #[cfg(target_os = "macos")]
    {
        settings::localize(&window, language == "zh-CN").map_err(err)?;
        if window.label() == "settings" {
            return Ok(());
        }
    }
    window
        .set_title(if language == "zh-CN" {
            "备份管理器"
        } else {
            "Backup Manager"
        })
        .map_err(err)
}

fn display_result(op: &str, result: R<Value>, english: bool) -> R<Value> {
    // The UI can redraw historical logs in either language without changing
    // saved events or re-reading tasks from disk.
    if op == "state" {
        let mut state = result.map_err(|s| if english { messages::english(&s) } else { s })?;
        if let Some(logs) = state["logs"].as_array_mut() {
            for event in logs {
                for field in ["action", "detail"] {
                    if let Some(text) = event[field].as_str() {
                        let translated = messages::english(text);
                        event[format!("{field}En")] = json!(translated);
                    }
                }
            }
        }
        return Ok(state);
    }
    if !english {
        return result;
    }
    let value = result.map_err(|s| messages::english(&s))?;
    if matches!(op, "restore" | "check" | "backup" | "probe" | "keycopy") {
        if let Some(text) = value.as_str() {
            return Ok(json!(messages::english(text)));
        }
    }
    Ok(value)
}
#[tauri::command]
async fn invoke_task(op: String, x: Value, language: Option<String>) -> R<Value> {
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
        let result = display_result(&op, action(&op, x), language.as_deref() == Some("en"));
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
    #[cfg(unix)]
    unsafe {
        libc::umask(0o077);
    }
    #[cfg(unix)]
    {
        let mut paths = std::env::var_os("PATH")
            .map(|p| std::env::split_paths(&p).collect::<Vec<_>>())
            .unwrap_or_default();
        for dir in [
            "/usr/bin",
            "/bin",
            "/usr/local/bin",
            "/opt/homebrew/bin",
            "/Applications/Docker.app/Contents/Resources/bin",
        ] {
            if !paths.iter().any(|p| p == Path::new(dir)) {
                paths.push(PathBuf::from(dir));
            }
        }
        if let Ok(value) = std::env::join_paths(paths) {
            std::env::set_var("PATH", value);
        }
    }
    let args: Vec<_> = std::env::args().collect();
    if args.len() == 3 && args[1] == "--job" {
        std::process::exit(if scheduled(&args[2]).is_ok() { 0 } else { 1 })
    }
    #[cfg(all(windows, feature = "qa"))]
    if args.get(1).map(String::as_str) == Some("--test-lan") {
        let r = lan_smoke();
        fs::write(root().join("lan-result.txt"), format!("{:?}", r)).unwrap();
        std::process::exit(if r.is_ok() { 0 } else { 1 })
    }
    #[cfg(all(windows, feature = "qa"))]
    if args.get(1).map(String::as_str) == Some("--test") {
        let r = smoke();
        fs::write(root().join("qa-result.txt"), format!("{:?}", r)).unwrap();
        std::process::exit(if r.is_ok() { 0 } else { 1 })
    }
    #[cfg(feature = "qa")]
    if args.get(1).map(String::as_str) == Some("--test-local") {
        let r = smoke_local();
        fs::write(root().join("test-local.txt"), format!("{r:?}")).unwrap();
        std::process::exit(if r.is_ok() { 0 } else { 1 })
    }
    let builder = tauri::Builder::default();
    #[cfg(target_os = "macos")]
    let builder = builder.setup(|app| {
        settings::install(app)?;
        Ok(())
    });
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
        .invoke_handler(tauri::generate_handler![versions::release_info,versions::release_task,invoke_task, set_language, settings_event])
        .on_window_event(|w, event| {
            if w.label() != "main" {
                return;
            }
            #[cfg(target_os = "macos")]
            if matches!(event, tauri::WindowEvent::Destroyed) {
                use tauri::Manager;
                if let Some(settings) = w.get_webview_window("settings") {
                    let _ = settings.close();
                }
            }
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
