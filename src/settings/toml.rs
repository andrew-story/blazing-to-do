use config::Config;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct ServerToml {
    pub port: i32,
}

#[derive(Deserialize)]
pub struct PostgresToml {
    pub max_conn: i32,
    pub idle_conn: i32,
    pub idle_time: i32,
    pub max_idle_time: i32,
}

#[derive(Deserialize)]
pub struct JwtToml {
    pub expiration_time: i64,
}

#[derive(Deserialize)]
pub struct TomlConfig {
    pub server: ServerToml,
    pub postgres: PostgresToml,
    pub jwt: JwtToml,
}

impl TomlConfig {
    pub fn new() -> Self {
        let toml = Config::builder()
            .add_source(config::File::with_name("config"))
            .build()
            .unwrap()
            .try_deserialize()
            .unwrap();

        toml
    }
}
