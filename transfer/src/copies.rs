use crate::{remote::Peer, Job};
use anyhow::{ensure, Context, Result};
use chrono::Local;
use russh_sftp::protocol::{FileAttributes, OpenFlags};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashSet},
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Component, Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use tokio_util::io::SyncIoBridge;

const INDEX: &str = ".backupmanager-index.json";
#[derive(Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase")]
struct Index {
    #[serde(rename = "ID")]
    id: String,
    time: String,
    files: BTreeMap<String, String>,
    bytes: u64,
}
#[derive(Debug, PartialEq)]
struct Info {
    dir: bool,
    len: u64,
    modified: Option<SystemTime>,
}

fn segment(s: &str) -> bool {
    !s.is_empty()
        && !matches!(s, "." | "..")
        && !s.contains(['\0', '/'])
        && (!cfg!(windows)
            || (!s.contains(['\\', ':', '*', '?', '<', '>', '|', '"'])
                && !s.ends_with(['.', ' '])
                && !s.chars().any(char::is_control)))
}
fn safe(s: &str) -> bool {
    s.split('/').all(segment)
        && Path::new(s)
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
}
fn join(base: &str, p: &str) -> String {
    if p.is_empty() {
        base.into()
    } else if base.is_empty() {
        p.into()
    } else {
        format!("{base}/{p}")
    }
}
fn private_file(path: &Path) -> Result<File> {
    let mut options = OpenOptions::new();
    options.create_new(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    Ok(options.open(path)?)
}
fn private_dir(path: &Path) -> Result<()> {
    #[allow(unused_mut)]
    let mut b = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        b.mode(0o700);
    }
    b.create(path)?;
    Ok(())
}
pub struct Tree<'a> {
    pub base: String,
    peer: Option<&'a Peer>,
}
impl<'a> Tree<'a> {
    pub fn new(base: &str, peer: Option<&'a Peer>) -> Self {
        Self {
            base: base.into(),
            peer,
        }
    }
    fn path(&self, p: &str) -> PathBuf {
        Path::new(&self.base).join(p)
    }
    fn remote(&self, p: &str) -> String {
        join(&self.base, p)
    }
    fn info(&self, p: &str) -> Result<Info> {
        let (dir, file, len, modified) = if let Some(r) = self.peer {
            let m = r.rt.block_on(r.sftp.symlink_metadata(self.remote(p)))?;
            (
                m.is_dir(),
                m.file_type().is_file(),
                m.len(),
                m.modified().ok(),
            )
        } else {
            let m = fs::symlink_metadata(if p.is_empty() {
                PathBuf::from(&self.base)
            } else {
                self.path(p)
            })?;
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                ensure!(m.file_attributes() & 0x400 == 0, "请排除链接或重解析点 {p}");
            }
            (m.is_dir(), m.is_file(), m.len(), m.modified().ok())
        };
        ensure!(dir || file, "请排除符号链接或特殊文件 {p}");
        Ok(Info { dir, len, modified })
    }
    pub fn require_dir(&self) -> Result<()> {
        ensure!(self.info("")?.dir, "请选择实际目录");
        Ok(())
    }
    pub fn names(&self, p: &str) -> Result<Vec<String>> {
        let mut names = Vec::new();
        if let Some(r) = self.peer {
            for f in r.rt.block_on(r.sftp.read_dir(self.remote(p)))? {
                names.push(f.file_name());
            }
        } else {
            for f in fs::read_dir(self.path(p))? {
                names.push(
                    f?.file_name()
                        .into_string()
                        .map_err(|_| anyhow::anyhow!("文件名不是 UTF-8"))?,
                )
            }
        }
        names.sort();
        Ok(names)
    }
    fn reader(&self, p: &str) -> Result<Box<dyn Read>> {
        if let Some(r) = self.peer {
            let f = r.rt.block_on(r.sftp.open(self.remote(p)))?;
            Ok(Box::new(SyncIoBridge::new_with_handle(
                f,
                r.rt.handle().clone(),
            )))
        } else {
            Ok(Box::new(File::open(self.path(p))?))
        }
    }
    fn mkdir(&self, p: &str) -> Result<()> {
        if let Some(r) = self.peer {
            r.rt.block_on(r.sftp.create_dir(self.remote(p)))?
        } else {
            private_dir(&self.path(p))?
        }
        Ok(())
    }
    fn write(
        &self,
        p: &str,
        time: Option<SystemTime>,
        fill: impl FnOnce(&mut dyn Write) -> Result<()>,
    ) -> Result<()> {
        if let Some(r) = self.peer {
            let n = self.remote(p);
            let f = r.rt.block_on(r.sftp.open_with_flags(
                n.clone(),
                OpenFlags::CREATE | OpenFlags::WRITE | OpenFlags::EXCLUDE,
            ))?;
            let mut file = SyncIoBridge::new_with_handle(f, r.rt.handle().clone());
            fill(&mut file)?;
            file.flush()?;
            file.shutdown()?;
            if let Some(t) = time.and_then(|m| m.duration_since(UNIX_EPOCH).ok()) {
                let t = t.as_secs().min(u32::MAX as u64) as u32;
                r.rt.block_on(r.sftp.set_metadata(
                    n,
                    FileAttributes {
                        mtime: Some(t),
                        atime: Some(t),
                        ..Default::default()
                    },
                ))?;
            }
        } else {
            let mut f = private_file(&self.path(p))?;
            fill(&mut f)?;
            if let Some(t) = time {
                f.set_modified(t)?;
            }
            f.sync_all()?
        }
        Ok(())
    }
    fn walk(&self, j: &Job, mut f: impl FnMut(&str, &Info) -> Result<()>) -> Result<()> {
        let excludes = j
            .excludes
            .split([',', '，', '\n'])
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(glob::Pattern::new)
            .collect::<Result<Vec<_>, _>>()?;
        self.require_dir()?;
        let mut dirs = vec![String::new()];
        while let Some(dir) = dirs.pop() {
            ensure!(dir.split('/').count() < 128, "目录嵌套过深");
            let mut used = HashSet::new();
            for n in self.names(&dir)? {
                let p = join(&dir, &n);
                if excludes
                    .iter()
                    .any(|pat| pat.matches(&n) || pat.matches(&p))
                    || n == "备份恢复密钥"
                    || n.to_lowercase().ends_with(".vhdx")
                    || n.to_lowercase().ends_with(".vhd")
                {
                    continue;
                }
                ensure!(
                    segment(&n) && (!cfg!(windows) || used.insert(n.to_lowercase())),
                    "本机不支持此名称或有大小写冲突 {n}"
                );
                let m = self.info(&p).with_context(|| format!("读取 {p}"))?;
                f(&p, &m).with_context(|| format!("复制 {p}"))?;
                if m.dir {
                    dirs.push(p)
                } else {
                    ensure!(self.info(&p)? == m, "文件在读取期间发生变化 {p}")
                }
            }
        }
        Ok(())
    }
}

pub fn archive(j: &Job, src: &Tree) -> Result<()> {
    let mut tar = tar::Builder::new(io::BufWriter::new(io::stdout().lock()));
    let mut count = 0;
    src.walk(j, |p, m| {
        let mut h = tar::Header::new_gnu();
        h.set_mtime(
            m.modified
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .unwrap_or_default()
                .as_secs(),
        );
        if m.dir {
            h.set_entry_type(tar::EntryType::Directory);
            h.set_size(0);
            h.set_mode(0o700);
            tar.append_data(&mut h, p, io::empty())?;
        } else {
            h.set_entry_type(tar::EntryType::Regular);
            h.set_size(m.len);
            h.set_mode(0o600);
            let mut file = src.reader(p)?;
            tar.append_data(&mut h, p, (&mut file).take(m.len))?;
            count += 1;
        }
        Ok(())
    })?;
    ensure!(count > 0, "没有可备份的普通文件");
    tar.into_inner()?.flush()?;
    Ok(())
}
pub fn extract(folder: &Path) -> Result<()> {
    let mut archive = tar::Archive::new(File::open(folder.join("files.tar"))?);
    let base = folder.join("files");
    private_dir(&base)?;
    for e in archive.entries()? {
        let mut e = e?;
        let rel = e.path()?.to_string_lossy().trim_end_matches('/').to_owned();
        ensure!(safe(&rel), "归档路径越界或无效");
        let p = base.join(rel);
        let typ = e.header().entry_type();
        if typ.is_dir() {
            private_dir(&p)?;
            continue;
        }
        ensure!(typ.is_file(), "拒绝还原链接或特殊文件");
        let mut out = private_file(&p)?;
        let n = io::copy(&mut e, &mut out)?;
        ensure!(n == e.size(), "归档长度错误");
        if let Some(t) = UNIX_EPOCH.checked_add(std::time::Duration::from_secs(e.header().mtime()?))
        {
            out.set_modified(t)?;
        }
    }
    Ok(())
}

fn digest(hash: Sha256) -> String {
    hash.finalize().iter().map(|b| format!("{b:02x}")).collect()
}
fn verify(dst: &Tree, idx: &Index) -> Result<()> {
    ensure!(!idx.files.is_empty(), "清单为空");
    for (p, hash) in &idx.files {
        ensure!(safe(p), "清单路径越界");
        let mut prefix = String::new();
        for n in p.split('/') {
            prefix = join(&prefix, n);
            dst.info(&prefix)?;
        }
        let mut h = Sha256::new();
        let mut src = dst.reader(p)?;
        let mut buf = [0; 65536];
        loop {
            let n = src.read(&mut buf)?;
            if n == 0 {
                break;
            }
            h.update(&buf[..n]);
        }
        ensure!(digest(h) == *hash, "SHA256 校验失败 {p}");
    }
    Ok(())
}

pub fn plain(j: &Job, src: &Tree, target: Option<&Peer>) -> Result<()> {
    src.require_dir()?;
    if let Some(peer) = target {
        peer.ensure_parent(&j.repo)?;
    } else {
        fs::create_dir_all(&j.repo)?;
        if src.peer.is_none() {
            let src = fs::canonicalize(&src.base)?;
            let dst = fs::canonicalize(&j.repo)?;
            ensure!(
                !src.starts_with(&dst) && !dst.starts_with(&src),
                "源和目标路径重叠"
            );
        }
    }
    let root = Tree::new(&j.repo, target);
    root.require_dir()?;
    let now = Local::now();
    let name = format!(
        "{}-{:08x}",
        now.format("%Y-%m-%d_%H%M%S"),
        rand::random::<u32>()
    );
    let tmp = format!(".partial-{name}");
    root.mkdir(&tmp)?;
    let dst = Tree::new(&root.remote(&tmp), target);
    let mut idx = Index {
        id: j.id.clone(),
        time: now.to_rfc3339(),
        ..Default::default()
    };
    src.walk(j, |p, m| {
        ensure!(!p.eq_ignore_ascii_case(INDEX), "清单文件名被占用");
        if m.dir {
            return dst.mkdir(p);
        }
        let mut file = src.reader(p)?;
        let mut hash = Sha256::new();
        let mut len = 0u64;
        dst.write(p, m.modified, |w| {
            let mut buffer = [0; 65536];
            loop {
                let n = file.read(&mut buffer)?;
                if n == 0 {
                    break;
                }
                len += n as u64;
                hash.update(&buffer[..n]);
                w.write_all(&buffer[..n])?;
            }
            ensure!(len == m.len, "文件大小变化");
            Ok(())
        })?;
        idx.files.insert(p.into(), digest(hash));
        idx.bytes += len;
        Ok(())
    })?;
    verify(&dst, &idx)?;
    dst.write(INDEX, None, |w| {
        serde_json::to_writer(w, &idx)?;
        Ok(())
    })?;
    if let Some(r) = target {
        r.rt.block_on(r.sftp.rename(dst.base, root.remote(&name)))?;
    } else {
        fs::rename(root.path(&tmp), root.path(&name))?;
    }
    println!(
        "{}",
        crate::display(&format!(
            "{name} · {} 个文件 · SHA256 校验通过",
            idx.files.len()
        ))
    );
    Ok(())
}
pub fn history(j: &Job, check: bool) -> Result<()> {
    let mut rows = Vec::new();
    if !Path::new(&j.repo).exists() && !check {
        println!("[]");
        return Ok(());
    }
    for e in fs::read_dir(&j.repo)? {
        let e = e?;
        let n = e.file_name().to_string_lossy().to_string();
        if !e.file_type()?.is_dir()
            || n.len() != 26
            || n.as_bytes()[17] != b'-'
            || n.starts_with('.')
        {
            continue;
        }
        let idx: Index =
            serde_json::from_reader(io::BufReader::new(File::open(e.path().join(INDEX))?))?;
        ensure!(j.id == idx.id, "目录属于不同任务");
        if check {
            verify(&Tree::new(&e.path().to_string_lossy(), None), &idx)?;
        }
        rows.push(json!({"id":n,"time":idx.time,"short_id":n,"summary":{"total_files_processed":idx.files.len(),"total_bytes_processed":idx.bytes}}));
    }
    rows.sort_by(|a, b| b["id"].as_str().cmp(&a["id"].as_str()));
    if check {
        ensure!(!rows.is_empty(), "未找到已完成的快照");
        println!("已验证 {} 个日期目录", rows.len())
    } else {
        serde_json::to_writer(io::stdout(), &rows)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn traversal() {
        for p in ["../x", "/top", "dir/../../data", "dir//name", "./a"] {
            assert!(!safe(p))
        }
        assert!(safe("相册/photo.png"));
    }
    #[test]
    fn old_manifest() {
        let idx: Index = serde_json::from_str(
            r#"{"ID":"old","Time":"2020-01-01T00:00:00Z","Files":{"a":"b"},"Bytes":3}"#,
        )
        .unwrap();
        assert_eq!(idx.id, "old");
        assert_eq!(idx.bytes, 3);
    }
}
