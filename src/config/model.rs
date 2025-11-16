use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Config {
    #[serde(default = "default_host")]
    pub host: String,

    #[serde(default = "default_port")]
    pub port: u16,

    #[serde(default = "default_threads_num")]
    pub threads_num: usize,
}

fn default_host() -> String {
    "127.0.0.1".to_string()
}

fn default_port() -> u16 {
    8090
}

fn default_threads_num() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get() as usize)
        .expect("failed to get or map parallelism")
}
