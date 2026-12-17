//! Native sender and desktop transfer helper. The original command and
//! JSON wire formats are retained for existing tasks and automation.
mod copies;
mod remote;
mod sender;

use anyhow::{bail, ensure, Context, Result};
use serde::{Deserialize, Serialize};
use std::{env, path::Path};

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Job {
    kind: String,
    host: String,
    user: String,
    port: u16,
    identity: String,
    fingerprint: String,
    src: String,
    repo: String,
    id: String,
    excludes: String,
    folder: String,
}

fn remote_path(s: &str) -> Result<()> {
    ensure!(
        s.starts_with('/')
            && !s.contains('\\')
            && !s.chars().any(char::is_control)
            && s.split('/').skip(1).all(|v| !matches!(v, "" | "." | "..")),
        "需要不带结尾斜杠的 SFTP 绝对路径"
    );
    Ok(())
}

fn run() -> Result<()> {
    let mut args = env::args().skip(1);
    let mode = args.next().unwrap_or_default();
    if mode == "push" {
        return sender::push(args);
    }
    if matches!(mode.as_str(), "" | "-h" | "--help") {
        println!("{}", sender::HELP);
        return Ok(());
    }
    let j: Job = serde_json::from_str(
        &env::var("BM_REQUEST").context("使用 backup-transfer push -h 查看参数")?,
    )?;
    match mode.as_str() {
        "relay" => remote::relay(&j),
        "list" | "verify" => copies::history(&j, mode == "verify"),
        "extract" => copies::extract(Path::new(&j.folder)),
        "stream" | "probe" | "plain" => {
            if j.kind == "sftp" {
                remote_path(&j.src)?;
                let peer = remote::Peer::connect(&j)?;
                let source = copies::Tree::new(&j.src, Some(&peer));
                source.require_dir()?;
                match mode.as_str() {
                    "probe" => {
                        println!("认证成功，目录可读，共 {} 项", source.names("")?.len());
                        Ok(())
                    }
                    "stream" => copies::archive(&j, &source),
                    _ => copies::plain(&j, &source, None),
                }
            } else {
                ensure!(mode == "plain" && j.kind == "win", "无效来源");
                copies::plain(&j, &copies::Tree::new(&j.src, None), None)
            }
        }
        _ => bail!("未知命令"),
    }
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e:#}");
        std::process::exit(1)
    }
}
