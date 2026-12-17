//! OS integration kept out of the storage and task engine.
use crate::{data, err, output, proc, txt, Job, R};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::*;
#[cfg(unix)]
mod unix;
#[cfg(unix)]
pub use unix::*;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::*;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::*;

pub fn home() -> PathBuf {
    dirs::home_dir().expect("缺少用户主目录")
}
pub fn app_data() -> PathBuf {
    #[cfg(windows)]
    return dirs::data_local_dir()
        .expect("LocalAppData")
        .join("YemuBackup");
    #[cfg(unix)]
    return dirs::data_local_dir()
        .unwrap_or_else(|| home().join(".local/share"))
        .join("YemuBackup");
}
pub fn desktop() -> PathBuf {
    dirs::desktop_dir().unwrap_or_else(|| home().join("Desktop"))
}

pub fn settings() -> PathBuf {
    data().join("default-folder.json")
}
pub fn base() -> PathBuf {
    fs::read(settings())
        .ok()
        .and_then(|b| serde_json::from_slice::<PathBuf>(&b).ok())
        .filter(|p| p.is_absolute())
        .unwrap_or_else(default_dir)
}
pub fn configure(s: &str) -> R<()> {
    let p = Path::new(s);
    crate::storage_path(s)?;
    if !p.is_dir()
        || crate::overlap(p, &data())?
        || crate::overlap(p, &crate::desk()?)?
        || (!cfg!(feature = "qa") && crate::overlap(p, &crate::root())?)
    {
        return Err("请选现有独立目录，避开程序、配置和恢复密钥目录".into());
    }
    is_online(p)?;
    let tmp = settings().with_extension("tmp");
    fs::write(&tmp, serde_json::to_vec(p).map_err(err)?).map_err(err)?;
    fs::rename(tmp, settings()).map_err(err)
}
pub fn disk(base: &Path) -> Value {
    if is_online(base).is_err() {
        return Value::Null;
    }
    if let Some(p) = base.ancestors().find(|p| p.is_dir()) {
        if let (Ok(free), Ok(total)) = (fs2::available_space(p), fs2::total_space(p)) {
            if total > 0 {
                return json!({"free":free,"total":total,"path":txt(base)});
            }
        }
    }
    Value::Null
}
pub fn helper(name: &str) -> PathBuf {
    crate::root()
        .join("bin")
        .join(format!("{}{}", name, std::env::consts::EXE_SUFFIX))
}
pub fn create_secret_dir(p: &Path) -> R<()> {
    if let Ok(meta) = p.symlink_metadata() {
        if !meta.is_dir() || meta.file_type().is_symlink() {
            return Err("密钥位置不是独立目录".into());
        }
    }
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.recursive(true).create(p).map_err(err)
}
#[cfg(unix)]
pub(super) fn calendar(j: &Job) -> (u32, u32) {
    let (h, m) = j.time.split_once(':').expect("validated time");
    (h.parse().unwrap(), m.parse().unwrap())
}
