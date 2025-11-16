mod config;

async fn serve(_config: config::Config) -> Result<(), Box<dyn std::error::Error>> {
    println!("Service started!");

    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = config::load_config()?;
    println!("Config: {config:?}");

    let rt = tokio::runtime::Builder::new_current_thread()
        .worker_threads(config.threads_num as usize)
        .enable_all()
        .build()?;

    rt.block_on(async move {
        println!("Tokio runtime running with {} threads", config.threads_num);
        serve(config).await?;
        Ok(())
    })
}
