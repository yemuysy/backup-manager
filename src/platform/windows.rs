use super::*;
use crate::raw;
use std::process::Command;
pub(crate) fn system(tool: &str) -> PathBuf {
    PathBuf::from(std::env::var_os("SystemRoot").unwrap())
        .join("System32")
        .join(tool)
}
pub(crate) fn ps(code: &str) -> Command {
    let mut c = proc(system(r"WindowsPowerShell\v1.0\powershell.exe"));
    c.args(["-NoProfile","-NonInteractive","-Sta","-Command",&format!("$ErrorActionPreference='Stop';[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false);{code}")]);
    c
}
pub(crate) fn distros(running: bool) -> Vec<String> {
    let mut c = proc(system("wsl.exe"));
    c.arg("--list");
    if running {
        c.arg("--running");
    }
    c.arg("--quiet");
    let Ok(o) = raw(&mut c) else { return vec![] };
    if !o.status.success() {
        return vec![];
    }
    String::from_utf16_lossy(
        &o.stdout
            .chunks_exact(2)
            .map(|b| u16::from_le_bytes([b[0], b[1]]))
            .collect::<Vec<_>>(),
    )
    .lines()
    .map(|x| x.trim().trim_start_matches('\u{feff}').to_string())
    .filter(|x| !x.is_empty())
    .collect()
}
pub(crate) fn local_path(s: &str) -> R<()> {
    let b = s.as_bytes();
    if b.len() < 4
        || !b[0].is_ascii_alphabetic()
        || b[1] != b':'
        || b[2] != b'\\'
        || s[3..].split('\\').any(|x| {
            x.is_empty()
                || x.ends_with(['.', ' '])
                || x.contains(['<', '>', '"', ':', '|', '?', '*', '/'])
        })
        || s.chars().any(char::is_control)
    {
        return Err("请选择本地盘上的子文件夹，不能使用盘符根目录、相对路径或网络路径".into());
    }
    Ok(())
}
pub(crate) fn schedule(j: &Job, off: bool) -> R<()> {
    let mut cmd = ps(if off {
        r#"if(Get-ScheduledTask -TaskName $env:YM_TASK -TaskPath '\' -ErrorAction SilentlyContinue){Unregister-ScheduledTask -TaskName $env:YM_TASK -TaskPath '\' -Confirm:$false}"#
    } else {
        r#"
 $user=[Security.Principal.WindowsIdentity]::GetCurrent().Name
 $action=New-ScheduledTaskAction -Execute $env:YM_EXE -Argument ('--job '+$env:YM_ID)
 $tr=if ($env:YM_FREQ -eq 'weekly'){New-ScheduledTaskTrigger -Weekly -DaysOfWeek Sunday -At $env:YM_TIME}else{New-ScheduledTaskTrigger -Daily -At $env:YM_TIME}
 $p=New-ScheduledTaskPrincipal -UserId $user -LogonType Interactive -RunLevel Limited
 $opts=New-ScheduledTaskSettingsSet -MultipleInstances IgnoreNew -ExecutionTimeLimit ([TimeSpan]::Zero) -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries
 Register-ScheduledTask -TaskName $env:YM_TASK -Action $action -Trigger $tr -Settings $opts -Principal $p -Description 'Backup Manager' -Force | Out-Null"#
    });
    cmd.env("YM_TASK", format!("YemuBackup-{}", j.id))
        .env("YM_ID", &j.id)
        .env("YM_TIME", &j.time)
        .env("YM_EXE", std::env::current_exe().map_err(err)?)
        .env("YM_FREQ", &j.period);
    output(&mut cmd).map(|_| ())
}

pub const NAME: &str = "Windows";
pub fn default_dir() -> PathBuf {
    let e = Path::new(r"E:\");
    if e.is_dir() {
        e.join("BackupManager")
    } else {
        home().join("BackupManager")
    }
}
pub fn is_online(path: &Path) -> R<()> {
    let root = path.ancestors().last().ok_or("缺少盘符或共享目录")?;
    if !root.is_dir() {
        return Err("目标盘或网络共享未连接".into());
    }
    Ok(())
}
pub fn open_dir(p: &Path) -> R<()> {
    proc(Path::new(&std::env::var_os("SystemRoot").unwrap()).join("explorer.exe"))
        .arg(p)
        .spawn()
        .map_err(err)?;
    Ok(())
}
