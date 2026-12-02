use std::net::SocketAddr;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub database_path: PathBuf,
    pub session_ttl_days: i64,
    pub cookie_secure: bool,
    pub dev_assets_dir: Option<PathBuf>,
    pub seed_demo_on_boot: bool,
}

impl Config {
    pub fn from_env() -> Self {
        let host = std::env::var("BIZZY_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
        let port = std::env::var("BIZZY_PORT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(8080);
        let database_path = std::env::var("BIZZY_DB_PATH")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("./data/bizzy.db"));
        let session_ttl_days = std::env::var("BIZZY_SESSION_TTL_DAYS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(14);
        let cookie_secure = std::env::var("BIZZY_COOKIE_SECURE")
            .map(|v| matches!(v.to_ascii_lowercase().as_str(), "1" | "true" | "yes"))
            .unwrap_or(false);
        let dev_assets_dir = std::env::var("BIZZY_DEV_ASSETS_DIR")
            .ok()
            .filter(|v| !v.is_empty())
            .map(PathBuf::from);
        let seed_demo_on_boot = std::env::var("BIZZY_SEED_DEMO")
            .map(|v| matches!(v.to_ascii_lowercase().as_str(), "1" | "true" | "yes"))
            .unwrap_or(false);

        Self {
            host,
            port,
            database_path,
            session_ttl_days,
            cookie_secure,
            dev_assets_dir,
            seed_demo_on_boot,
        }
    }

    pub fn bind_addr(&self) -> Result<SocketAddr, std::net::AddrParseError> {
        format!("{}:{}", self.host, self.port).parse()
    }
}
