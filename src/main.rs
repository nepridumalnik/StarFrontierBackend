mod config;
mod starfrontier;

use std::net::SocketAddr;

use starfrontier::{StarFrontierServer, StarFrontierService};
use tonic::transport::Server;

async fn serve(config: config::Config) -> Result<(), Box<dyn std::error::Error>> {
    let addr: SocketAddr = format!("{}:{}", config.host, config.port).parse()?;
    println!("Service started on {addr}");

    let service = StarFrontierService::default();

    Server::builder()
        .add_service(StarFrontierServer::new(service))
        .serve(addr)
        .await?;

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
