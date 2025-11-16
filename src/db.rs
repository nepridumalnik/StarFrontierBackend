use std::error::Error;

use deadpool_postgres::{Config as PgConfig, Pool, PoolConfig, Runtime};
use tokio_postgres::NoTls;

pub type DbPool = Pool;

pub fn create_pool(database_url: &str, max_size: usize) -> Result<DbPool, Box<dyn Error>> {
    if database_url.trim().is_empty() {
        return Err("database_url cannot be empty".into());
    }

    let mut cfg = PgConfig::new();
    cfg.url = Some(database_url.to_string());
    cfg.pool = Some(PoolConfig {
        max_size: max_size.max(1),
        ..Default::default()
    });

    let pool = cfg.create_pool(Some(Runtime::Tokio1), NoTls)?;
    Ok(pool)
}
