use std::{env, net::SocketAddr};

#[derive(Debug, Clone)]
pub struct Config {
    pub bind_addr: SocketAddr,
    pub database_url: String,
    pub log_level: String,
    pub timezone: String,
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        let host = env::var("APP_HOST").unwrap_or_else(|_| "127.0.0.1".to_owned());
        let port = env::var("APP_PORT").unwrap_or_else(|_| "8080".to_owned());
        let bind_addr = format!("{host}:{port}")
            .parse()
            .map_err(|_| ConfigError::InvalidBindAddress)?;

        let database_url = env::var("DATABASE_URL")
            .map_err(|_| ConfigError::MissingDatabaseUrl)?;
        if !database_url.starts_with("postgres://")
            && !database_url.starts_with("postgresql://")
        {
            return Err(ConfigError::InvalidDatabaseUrl);
        }

        Ok(Self {
            bind_addr,
            database_url,
            log_level: env::var("LOG_LEVEL").unwrap_or_else(|_| "info".to_owned()),
            timezone: env::var("APP_TIMEZONE").unwrap_or_else(|_| "Europe/Moscow".to_owned()),
        })
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("APP_HOST or APP_PORT does not form a valid socket address")]
    InvalidBindAddress,
    #[error("DATABASE_URL is required")]
    MissingDatabaseUrl,
    #[error("DATABASE_URL must use postgres:// or postgresql://")]
    InvalidDatabaseUrl,
}
