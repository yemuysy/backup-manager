use super::*;

pub const NAME: &str = "Linux";
fn quoted(exe: &str) -> R<String> {
    if exe.chars().any(char::is_control) {
        return Err("程序路径含控制字符".into());
    }
    Ok(exe
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('%', "%%")
        .replace('$', "$$"))
}
fn timer(j: &Job) -> String {
    let (hour, min) = calendar(j);
    let prefix = match j.period.as_str() {
        "weekly" => "Sun *-*-*",
        "monthly" => "*-*-01",
        _ => "*-*-*",
    };
    format!("[Unit]\nDescription=Backup Manager timer\n[Timer]\nOnCalendar={prefix} {hour:02}:{min:02}:00\nPersistent=false\nAccuracySec=1min\n[Install]\nWantedBy=timers.target\n")
}
fn ctl(args: &[&str]) -> R<String> {
    output(proc("systemctl").arg("--user").args(args))
}
pub fn schedule(j: &Job, off: bool) -> R<()> {
    let dir = dirs::config_dir()
        .unwrap_or_else(|| home().join(".config"))
        .join("systemd/user");
    let id = format!("backup-manager-{}", j.id);
    let tm = format!("{id}.timer");
    let service = dir.join(format!("{id}.service"));
    let unit = dir.join(&tm);
    let exe = quoted(&txt(&std::env::current_exe().map_err(err)?))?;
    let definition=format!("[Unit]\nDescription=Backup Manager\n[Service]\nType=oneshot\nUMask=0077\nExecStart=\"{exe}\" --job {}\n",j.id);
    if unit.exists() {
        ctl(&["disable", "--now", &tm])?;
    }
    install_file(&service, &definition, off)?;
    install_file(&unit, &timer(j), off)?;
    ctl(&["daemon-reload"])?;
    if !off {
        ctl(&["enable", "--now", &tm])?;
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn intervals() {
        let mut j = Job::default();
        j.time = "04:05".into();
        for (freq, prefix) in [
            ("daily", "*-*-*"),
            ("weekly", "Sun *-*-*"),
            ("monthly", "*-*-01"),
        ] {
            j.period = freq.into();
            assert!(timer(&j).contains(&format!("{prefix} 04:05:00")));
        }
    }
}
