use anyhow::Ok;
use russh::client;
use std::sync::Arc;
use std::time::Duration;

pub static CONFIG: std::sync::LazyLock<Arc<client::Config>> =
    std::sync::LazyLock::new(|| {
        Arc::new(client::Config {
            keepalive_interval: Some(Duration::from_secs(15)),
            keepalive_max: 3,
            ..Default::default()
        })
    });

pub struct SshHandler;

impl russh::client::Handler for SshHandler {
type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        _server_public_key: &russh::keys::PublicKeyOrCertificate,
    ) -> std::result::Result<bool, russh::Error> {
        std::result::Result::Ok(true)
    }
}

pub struct SshConnection<H: russh::client::Handler + 'static> {
    pub host: String,
    pub pass: String,
    pub username: String,
    pub port: u16,
    pub session: Option<russh::client::Handle<H>>,
}

impl<H: russh::client::Handler> SshConnection<H>
where
H: russh::client::Handler,
H::Error: std::error::Error + Send + Sync + 'static,
{

    pub async fn connect(&mut self, handler: H) -> anyhow::Result<()> {
        let session = client::connect(CONFIG.clone(), (self.host.as_str(), self.port), handler).await?;

        self.session = Some(session);
        Ok(())
    }
}