use crate::{copies, remote::Peer, remote_path, Job};
use anyhow::{bail, ensure, Result};
use std::{env, fs, path::Path, process::Command};

const USAGE: &str = "backup-transfer push -host IP -port 22 -user NAME -key PRIVATE_KEY -fingerprint SHA256:... -src LOCAL_DIR -dest /remote/path [-password-file FILE | -encrypted=false] [-restic PATH] [-exclude GLOB]";
pub fn help(chinese: bool) -> String {
    let title = if chinese {
        "将本机目录推送到局域网 SFTP 服务器"
    } else {
        "Push a local folder to an SFTP server on your LAN"
    };
    let mut help = format!("{title}\n\n{USAGE}\n");
    for (flag, en, zh) in [
        (
            "-host",
            "Private IPv4 address of the server",
            "服务器的局域网 IPv4 地址",
        ),
        ("-port", "SSH port, default 22", "SSH 端口，默认 22"),
        ("-user", "SSH username", "SSH 用户名"),
        (
            "-key",
            "Local path to a dedicated passphrase-free SSH private key",
            "本机独立的无口令 SSH 私钥文件路径",
        ),
        (
            "-fingerprint",
            "Verified SHA256: host fingerprint",
            "已核实的 SHA256: 主机指纹",
        ),
        (
            "-src",
            "Absolute local source folder",
            "本机源目录的绝对路径",
        ),
        (
            "-dest",
            "Absolute remote folder with no trailing slash",
            "远程目录绝对路径，不带末尾斜杠",
        ),
        (
            "-password-file",
            "Required for encryption (default). Store separately, 12+ characters.",
            "默认加密，需单独保存至少 12 个字符的密码文件。",
        ),
        (
            "-encrypted=false",
            "Write unencrypted full copies into dated folders",
            "不加密，每次保存到独立的日期目录",
        ),
        (
            "-restic",
            "Restic executable for encrypted backups",
            "加密备份使用的 Restic 可执行文件",
        ),
        (
            "-exclude",
            "Exclusion pattern for plain copies only",
            "仅普通副本可用的排除规则",
        ),
        ("-h, --help", "Show help", "显示帮助"),
        (
            "BM_LANGUAGE",
            "Set this environment variable to en or zh-CN",
            "环境变量可设为 en 或 zh-CN",
        ),
    ] {
        let hint = if chinese { zh } else { en };
        help.push_str(&format!("\n  {flag:<20} {hint}"));
    }
    help
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_languages_document_the_same_options() {
        let en = help(false);
        let zh = help(true);
        assert!(en.contains("Push a local folder"));
        assert!(zh.contains("推送到局域网"));
        assert_eq!(en.lines().nth(2), zh.lines().nth(2));
        for flag in USAGE
            .split_whitespace()
            .filter(|s| s.trim_start_matches('[').starts_with('-'))
        {
            let flag = flag.trim_matches(['[', ']']);
            for doc in [&en, &zh] {
                assert!(doc.contains(&format!("\n  {flag} ")))
            }
        }
    }
}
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
            println!("{}", help(crate::chinese()));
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
