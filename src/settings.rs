//! Add the standard Settings command to the existing macOS application menu.
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, Wry,
};

struct Entry(MenuItem<Wry>);

fn title(zh: bool) -> &'static str {
    if zh {
        "备份管理器 设置"
    } else {
        "Backup Manager Settings"
    }
}

pub fn localize(window: &WebviewWindow, zh: bool) -> tauri::Result<()> {
    window
        .state::<Entry>()
        .0
        .set_text(if zh { "设置…" } else { "Settings…" })?;
    if window.label() == "settings" {
        window.set_title(title(zh))?;
    }
    Ok(())
}

pub fn install(app: &tauri::App) -> tauri::Result<()> {
    let menu = Menu::default(app.handle())?;
    let entry = MenuItem::with_id(app, "settings", "Settings…", true, Some("Cmd+Comma"))?;
    if let Some(items) = menu.items()?.first().and_then(|item| item.as_submenu()) {
        items.insert(&entry, 2)?;
        items.insert(&PredefinedMenuItem::separator(app)?, 3)?;
    }
    app.set_menu(menu)?;
    app.manage(Entry(entry));
    app.on_menu_event(|app, event| {
        if event.id().as_ref() != "settings" {
            return;
        }
        if let Some(active) = app.get_webview_window("settings") {
            let _ = active.show();
            let _ = active.set_focus();
            return;
        }
        let zh = app
            .state::<Entry>()
            .0
            .text()
            .is_ok_and(|s| s.starts_with("设置"));
        if WebviewWindowBuilder::new(app, "settings", WebviewUrl::App("settings.html".into()))
            .title(title(zh))
            .inner_size(520., 470.)
            .minimizable(false)
            .maximizable(false)
            .resizable(false)
            .center()
            .build()
            .is_err()
        {
            if let Some(main) = app.get_webview_window("main") {
                let _ = main.eval("window.openPreferences?.()");
            }
        }
    });
    Ok(())
}
