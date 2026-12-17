use super::*;
pub const NAME: &str = "macOS";
fn plist(j: &Job, label: &str, exe: &str) -> String {
    let exe = exe
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let (h, m) = calendar(j);
    let extra = match j.period.as_str() {
        "weekly" => "<key>Weekday</key><integer>0</integer>",
        "monthly" => "<key>Day</key><integer>1</integer>",
        _ => "",
    };
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>Label</key><string>{label}</string>
<key>ProgramArguments</key><array><string>{exe}</string><string>--job</string><string>{}</string></array>
<key>StartCalendarInterval</key><dict><key>Hour</key><integer>{h}</integer><key>Minute</key><integer>{m}</integer>{extra}</dict>
</dict></plist>"#,
        j.id
    )
}
pub fn schedule(j: &Job, off: bool) -> R<()> {
    let exe = txt(&std::env::current_exe().map_err(err)?);
    if exe.contains("/AppTranslocation/") || exe.starts_with("/Volumes/") {
        return Err("请将应用复制到应用程序目录后再启用计划".into());
    }
    let label = format!("local.yemu.backupmanager.{}", j.id);
    let path = home()
        .join("Library/LaunchAgents")
        .join(format!("{label}.plist"));
    let domain = format!("gui/{}", unsafe { libc::getuid() });
    let target = format!("{domain}/{label}");
    if proc("/bin/launchctl")
        .args(["print", &target])
        .output()
        .map_err(err)?
        .status
        .success()
    {
        output(proc("/bin/launchctl").args(["bootout", &target]))?;
    }
    install_file(&path, &plist(j, &label, &exe), off)?;
    if !off {
        output(
            proc("/bin/launchctl")
                .args(["bootstrap", &domain])
                .arg(path),
        )?;
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn escaped() {
        let mut j = Job::default();
        j.period = "weekly".into();
        let xml = plist(&j, "test", "/Users/A & B/App");
        assert!(xml.contains("A &amp; B"));
        assert!(xml.contains("Weekday"));
    }
}
