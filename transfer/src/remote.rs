use crate::Job;
use anyhow::{ensure, Context, Result};
use russh::{
    client,
    keys::{self, HashAlg, PrivateKeyWithHashAlg, PublicKeyOrCertificate},
};
use russh_sftp::client::SftpSession;
use std::{net::Ipv4Addr, sync::Arc, time::Duration};
use tokio::runtime::Runtime;

struct Pin(String);
impl client::Handler for Pin {
    type Error = anyhow::Error;
    async fn check_server_key(&mut self, k: &PublicKeyOrCertificate) -> Result<bool> {
        let PublicKeyOrCertificate::PublicKey { key, .. } = k else {
            return Ok(false);
        };
        ensure!(
            key.fingerprint(HashAlg::Sha256).to_string() == self.0,
            "主机指纹不匹配，连接已拒绝"
        );
        Ok(true)
    }
}

async fn open(j: &Job) -> Result<(client::Handle<Pin>, russh::ChannelStream<client::Msg>)> {
    let ip: Ipv4Addr = j.host.parse().context("需要局域网 IPv4")?;
    ensure!(
        (ip.is_private() || ip.is_loopback()) && j.port > 0 && !j.user.is_empty(),
        "请检查局域网地址、端口与用户"
    );
    ensure!(
        j.fingerprint.starts_with("SHA256:") && j.fingerprint.len() == 50,
        "请核对主机指纹"
    );
    let k = keys::load_secret_key(&j.identity, None).context("无法读取无口令 SSH 私钥")?;
    let cfg = client::Config {
        inactivity_timeout: Some(Duration::from_secs(300)),
        ..Default::default()
    };
    tokio::time::timeout(Duration::from_secs(25), async {
        let mut conn =
            client::connect(Arc::new(cfg), (ip, j.port), Pin(j.fingerprint.clone())).await?;
        let auth = conn
            .authenticate_publickey(&j.user, PrivateKeyWithHashAlg::new(Arc::new(k), None))
            .await?;
        ensure!(auth.success(), "密钥认证失败");
        let channel = conn.channel_open_session().await?;
        channel.request_subsystem(true, "sftp").await?;
        Ok((conn, channel.into_stream()))
    })
    .await
    .context("SSH 连接超时")?
}
pub struct Peer {
    pub sftp: SftpSession,
    _connection: client::Handle<Pin>,
    pub rt: Runtime,
}
impl Peer {
    pub fn connect(j: &Job) -> Result<Self> {
        let rt = Runtime::new()?;
        let (conn, stream) = rt.block_on(open(j))?;
        let sftp = rt.block_on(SftpSession::new(stream))?;
        Ok(Peer {
            sftp,
            _connection: conn,
            rt,
        })
    }
}
pub fn relay(j: &Job) -> Result<()> {
    let rt = Runtime::new()?;
    let result = rt.block_on(async {
        let (_c, mut stream) = open(j).await?;
        let mut stdio = tokio::io::join(tokio::io::stdin(), tokio::io::stdout());
        tokio::io::copy_bidirectional(&mut stdio, &mut stream).await?;
        Ok(())
    });
    rt.shutdown_background();
    result
}
