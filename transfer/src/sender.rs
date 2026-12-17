use crate::{copies, remote::Peer, remote_path, Job};
use anyhow::{bail, ensure, Result};
use std::{env, fs, path::Path, process::Command};

pub const HELP:&str="backup-transfer push -host IP -port 22 -user NAME -key PRIVATE_KEY -fingerprint SHA256:... -src LOCAL_DIR -dest /remote/path [-password-file FILE | -encrypted=false] [-restic PATH] [-exclude GLOB]";
impl Peer {
    pub fn ensure_parent(&self, p: &str) -> Result<()> {
        let mut base = String::new();
        for s in p.split('/').skip(1) {
            base.push('/');
            base.push_str(s);
            if !self.rt.block_on(self.sftp.try_exists(base.as_str()))? {
                self.rt.block_on(self.sftp.create_dir(base.as_str()))?
            }
            ensure!(
                self.rt
                    .block_on(self.sftp.symlink_metadata(base.as_str()))?
                    .is_dir(),
                "目标不是普通目录 {base}"
            );
        }
        Ok(())
    }
}
pub fn push(mut args: impl Iterator<Item = String>) -> Result<()> {
    let mut j = Job {
        port: 22,
        kind: "push".into(),
        id: "push".into(),
        ..Default::default()
    };
    let mut encrypted = true;
    let mut pass = String::new();
    let mut exe = String::from("restic");
    while let Some(arg) = args.next() {
        if matches!(arg.as_str(), "--help" | "-h") {
            println!("{HELP}");
            return Ok(());
        }
        let arg = arg.trim_start_matches('-');
        let (name, v) = match arg.split_once('=') {
            Some((n, v)) => (n, v.to_owned()),
            None => (
                arg,
                args.next()
                    .ok_or_else(|| anyhow::anyhow!("缺少参数 {arg}"))?,
            ),
        };
        match name {
            "host" => j.host = v,
            "user" => j.user = v,
            "port" => j.port = v.parse()?,
            "key" => j.identity = v,
            "fingerprint" => j.fingerprint = v,
            "src" => j.src = v,
            "dest" => j.repo = v,
            "password-file" => pass = v,
            "encrypted" => encrypted = v.parse()?,
            "restic" => exe = v,
            "exclude" => j.excludes = v,
            _ => bail!("未知参数 {name}"),
        }
    }
    remote_path(&j.repo)?;
    let root = Path::new(&j.src);
    ensure!(
        root.is_absolute() && root.parent().is_some() && fs::symlink_metadata(root)?.is_dir(),
        "请选择本机绝对目录"
    );
    let src = fs::canonicalize(root)?;
    ensure!(
        encrypted != pass.is_empty() && (!encrypted || j.excludes.is_empty()),
        "加密模式需要单独的 -password-file，-exclude 仅用于普通模式"
    );
    for p in [&j.identity, &pass] {
        if !p.is_empty() {
            ensure!(
                !fs::canonicalize(p)?.starts_with(&src),
                "不要把私钥或密码文件放在源目录中"
            )
        }
    }
    j.identity = std::path::absolute(&j.identity)?
        .to_string_lossy()
        .into_owned();
    let r = Peer::connect(&j)?;
    r.ensure_parent(&j.repo)?;
    let items = copies::Tree::new(&j.repo, Some(&r)).names("")?;
    let repo = items.iter().any(|f| f == "config");
    if !encrypted {
        ensure!(!repo, "不能将普通文件写入加密仓库");
        return copies::plain(&j, &copies::Tree::new(&j.src, None), Some(&r));
    }
    ensure!(repo || items.is_empty(), "新仓库必须为空");
    let pass = std::path::absolute(pass)?;
    ensure!(
        fs::read_to_string(&pass)?.trim().len() >= 12,
        "请提供至少 12 位的独立强密码文件"
    );
    let this = env::current_exe()?.to_string_lossy().replace('\\', "/");
    ensure!(
        !this.contains(['\'', '"', '\r', '\n', ',']),
        "工具路径含不能传给 Restic 的特殊字符"
    );
    let restic = if Path::new(&exe).components().count() > 1 {
        std::path::absolute(exe)?
    } else {
        exe.into()
    };
    let invoke = |args: &[&str]| -> Result<()> {
        let mut cmd = Command::new(&restic);
        for (k, _) in env::vars_os() {
            if k.to_string_lossy().to_uppercase().starts_with("RESTIC_") {
                cmd.env_remove(k);
            }
        }
        let status = cmd
            .current_dir(&src)
            .env("BM_REQUEST", serde_json::to_string(&j)?)
            .arg("-r")
            .arg(format!("sftp:backup:{}", j.repo))
            .arg("--password-file")
            .arg(&pass)
            .arg("-o")
            .arg(format!("sftp.command='{this}' relay"))
            .args(args)
            .status()?;
        ensure!(status.success(), "Restic 操作失败 {status}");
        Ok(())
    };
    if !repo {
        invoke(&["init"])?;
    }
    invoke(&[
        "backup",
        "--iexclude",
        "备份恢复密钥",
        "--iexclude",
        "*.vhdx",
        "--iexclude",
        "*.vhd",
        ".",
    ])
}
