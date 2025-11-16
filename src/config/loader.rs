use super::model::Config;
use dotenvy::dotenv;

pub fn load_config() -> Result<Config, Box<dyn std::error::Error>> {
    dotenv().ok();
    let cfg = envy::from_env::<Config>()?;
    Ok(cfg)
}
