use std::net::SocketAddr;
use std::process::ExitCode;

#[tokio::main]
async fn main() -> ExitCode {
    bootstrap::setup_tracing();
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(%error, "K-Radio could not start");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let config = config::load()?;
    let address = format!("{}:{}", config.server.host, config.server.port);
    let app = bootstrap::build(config).await?;
    tokio::spawn(app.maintenance.run());

    let listener = tokio::net::TcpListener::bind(&address).await?;
    tracing::info!(address, "K-Radio is listening");
    let broadcaster = app.broadcaster;
    axum::serve(
        listener,
        app.router
            .into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(async move {
        bootstrap::on_signal().await;
        broadcaster.close_all().await;
    })
    .await?;
    Ok(())
}
