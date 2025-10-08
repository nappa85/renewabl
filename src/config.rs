use std::net::SocketAddr;

use figment::{
    Figment, Result,
    providers::{Env, Format, Toml},
};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Config {
    pub database_url: String,
    pub bind_addr: SocketAddr,
}

impl Config {
    #[allow(clippy::result_large_err)]
    pub fn load() -> Result<Self> {
        Figment::new()
            .merge(Toml::file("renewabl.toml"))
            .merge(Env::prefixed("RENEWABL_"))
            .extract()
    }
}
