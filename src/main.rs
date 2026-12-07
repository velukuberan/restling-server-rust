//! `restling-server` binary: loads the settings, creates the database pool,
//! and serves the HTTP API until Ctrl-C or SIGTERM.

use std::io::IsTerminal;
use std::process::ExitCode;

use restling_server::app::{self, AppState};
use restling_server::infra::config::Settings;
use restling_server::infra::database;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_ansi(std::io::stderr().is_terminal())
        .init();

    let settings = match Settings::load() {
        Ok(settings) => settings,
        Err(error) => {
            tracing::error!("{error}");
            return ExitCode::FAILURE;
        }
    };

    let pool = database::connect_lazy(settings.database());
    let state = AppState::new(
        pool.clone(),
        settings.database().readiness_timeout_seconds(),
    );

    let address = settings.server().bind_address();
    let listener = match TcpListener::bind(address).await {
        Ok(listener) => listener,
        Err(error) => {
            tracing::error!(%address, %error, "cannot listen on the configured address");
            return ExitCode::FAILURE;
        }
    };
    tracing::info!(%address, "listening");

    let served = axum::serve(listener, app::router(state))
        .with_graceful_shutdown(shutdown_signal())
        .await;
    pool.close().await;

    match served {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(%error, "server stopped with an error");
            ExitCode::FAILURE
        }
    }
}

/// Completes on Ctrl-C or, on Unix, SIGTERM. A signal that cannot be
/// registered is ignored rather than treated as a shutdown request.
async fn shutdown_signal() {
    let interrupt = async {
        if tokio::signal::ctrl_c().await.is_err() {
            std::future::pending::<()>().await;
        }
    };

    #[cfg(unix)]
    let terminate = async {
        use tokio::signal::unix::{SignalKind, signal};
        match signal(SignalKind::terminate()) {
            Ok(mut stream) => {
                stream.recv().await;
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = interrupt => {}
        () = terminate => {}
    }
    tracing::info!("shutting down");
}
