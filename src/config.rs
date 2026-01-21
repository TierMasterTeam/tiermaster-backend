use std::{env, fmt::Debug, str::FromStr};

#[derive(
    Debug,
    Clone,
    getset::Getters
)]
#[getset(get = "pub")]  
pub struct AppConfig {
    ip: String,
    port: String,
    db_host: String,
    db_port: String,
    db_name: String,
    db_user: String,
    db_password: String,
    jwt_secret: Vec<u8>,
    refresh_days_limit: i64,
    request_timeout: u64,
    dev_origin: Option<String>,
}

impl AppConfig {
    pub fn load_from_env() -> Self {
        let ip = load_key_or("SERVER_IP", "127.0.0.1");
        let port = load_key_or("SERVER_PORT", "3000");
        let db_host = load_key("DATABASE_HOST");
        let db_port = load_key("DATABASE_PORT");
        let db_name = load_key("DATABASE_NAME");
        let db_user = load_key("DATABASE_USER");
        let db_password = load_key("DATABASE_PASSWORD");
        let jwt_secret = load_key("JWT_SECRET").into_bytes();
        let refresh_days_limit = load_and_parse_key_or("REFRESH_DAYS_LIMIT", 30);
        let request_timeout = load_and_parse_key_or("REQUEST_TIMEOUT", 30);
        let dev_origin = env::var("DEV_ORIGIN").ok();

        Self {  
            ip,
            port,
            db_name,
            db_password,
            db_user,
            db_host,
            db_port,
            jwt_secret,
            refresh_days_limit,
            request_timeout,
            dev_origin,
        }
    }
}

fn load_key(key: &str) -> String {
    let msg = format!("Missing required environment variable: {key}");
    env::var(key).expect(&msg)
}

fn load_key_or(key: &str, default: &str) -> String {
    env::var(key).unwrap_or(default.to_string())
}

#[allow(dead_code)]
fn load_and_parse_key<T>(key: &str) -> T 
where 
    T: FromStr,
    T::Err: Debug,
{
    let msg = format!("Invalid environment variable: {key}");
    load_key(key).parse().expect(&msg)

}

fn load_and_parse_key_or<T>(key: &str, default: T) -> T
where 
    T: FromStr,
    T::Err: Debug,
{
    let msg = format!("Invalid environment variable: {key}");
    match env::var(key) {
        Ok(key) => key.parse().expect(&msg),
        Err(_) => default,
    }
}