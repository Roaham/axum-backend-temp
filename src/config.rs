use std::{env, net::SocketAddr};

/// Configuración de la aplicación cargada desde variables de entorno.
#[derive(Debug, Clone)]
pub struct AppConfig {
    pub host: String,
    pub port: u16,
    pub app_env: String,
    pub cors_origin: String,
    pub request_timeout_secs: u64,
    pub log_format: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 3000,
            app_env: "development".to_string(),
            cors_origin: "*".to_string(),
            request_timeout_secs: 30,
            log_format: "compact".to_string(),
        }
    }
}

impl AppConfig {
    pub fn from_env() -> Self {
        let defaults = Self::default();
        let host = env::var("HOST").unwrap_or(defaults.host);
        let port = env::var("PORT")
            .ok()
            .and_then(|v| v.parse::<u16>().ok())
            .unwrap_or(defaults.port);
        let app_env = env::var("APP_ENV").unwrap_or(defaults.app_env);
        let cors_origin = env::var("CORS_ORIGIN").unwrap_or(defaults.cors_origin);
        let request_timeout_secs = env::var("REQUEST_TIMEOUT_SECS")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .filter(|v| *v > 0)
            .unwrap_or(defaults.request_timeout_secs);
        let log_format = env::var("LOG_FORMAT").unwrap_or(defaults.log_format);

        Self {
            host,
            port,
            app_env,
            cors_origin,
            request_timeout_secs,
            log_format,
        }
    }

    pub fn socket_addr(&self) -> Result<SocketAddr, std::net::AddrParseError> {
        format!("{}:{}", self.host, self.port).parse()
    }
}
