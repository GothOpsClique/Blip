use std::env;

#[derive(Clone)]
pub struct Config {
    pub host: String,
    pub port: u16,
}

impl Config {
    pub fn new() -> Self {
        let host = env::var("BLIP_HOST")
            .unwrap_or_else(|_| "127.0.0.1".to_string());
        
        let port: u16 = env::var("BLIP_PORT")
            .ok()
            .and_then(|p| p.parse().ok())
            .unwrap_or(6666);

        Config { host, port }
    }
}
