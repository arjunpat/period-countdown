//! The periods.io API server.
//!
//! ```text
//! periods-api              run the server
//! periods-api check        check settings, school data and database, then exit
//! periods-api check-data   check school data only (no settings or database needed)
//! ```

use std::{io::IsTerminal, net::SocketAddr, process::ExitCode};

use periods_api::{
    AllowedOrigins, AppState, Settings, app,
    config::{self, Config},
    db::Db,
};
use timing_data::{Dataset, LoadError};
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

/// The commit this binary was built from, which the release workflow sets.
const COMMIT: &str = match option_env!("PERIODS_API_COMMIT") {
    Some(commit) => commit,
    None => "a local build",
};

#[derive(PartialEq, Eq)]
enum Command {
    Serve,
    Check,
    CheckData,
}

#[tokio::main]
async fn main() -> ExitCode {
    // A missing .env file is fine; the environment may be set another way.
    let _ = dotenvy::dotenv();
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        // Colors only in a terminal, not in the systemd journal.
        .with_ansi(std::io::stdout().is_terminal())
        .init();

    let command = match std::env::args().nth(1).as_deref() {
        None => Command::Serve,
        Some("check") => Command::Check,
        Some("check-data") => Command::CheckData,
        Some(other) => {
            eprintln!("unknown command {other:?}; usage: periods-api [check | check-data]");
            return ExitCode::FAILURE;
        }
    };
    match run(command).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

async fn run(command: Command) -> Result<(), String> {
    if command == Command::CheckData {
        let dataset = load_dataset(&config::timing_data_dir())?;
        println!("{} schools ok", dataset.schools.len());
        return Ok(());
    }

    let config = Config::from_env().map_err(|error| error.to_string())?;
    let dataset = load_dataset(&config.timing_data_dir)?;
    let db = Db::connect(&config.database).await.map_err(|error| {
        format!(
            "could not connect to MySQL with {:?}: {error}",
            config.database
        )
    })?;
    db.create_schema()
        .await
        .map_err(|error| format!("could not create tables: {error}"))?;
    let problems = db
        .schema_problems()
        .await
        .map_err(|error| format!("could not read the schema: {error}"))?;
    if !problems.is_empty() {
        return Err(format!(
            "the database's tables don't match schema.sql:\n  {}",
            problems.join("\n  ")
        ));
    }
    if command == Command::Check {
        let version = db
            .server_version()
            .await
            .map_err(|error| format!("could not read the MySQL version: {error}"))?;
        println!("periods-api from {COMMIT}");
        println!(
            "{} schools ok, database {} ok (MySQL {version})",
            dataset.schools.len(),
            config.database.name
        );
        if config.production {
            println!("production: cookies for .periods.io, requests from periods.io sites");
        } else {
            println!("development: NODE_ENV isn't production, so periods.io can't use this server");
        }
        return Ok(());
    }

    let origins = if config.production {
        AllowedOrigins::production()
    } else {
        AllowedOrigins::development()
    };
    let settings = Settings {
        jwt_secret: config.jwt_secret,
        production: config.production,
        admin_emails: config.admin_emails,
        google_userinfo_url: config.google_userinfo_url,
    };
    let router = app(AppState::new(&dataset, db, settings), origins);

    let listeners = bind(&config.host, config.port).await?;
    for listener in &listeners {
        tracing::info!(
            address = %listener.local_addr().expect("bound listener has an address"),
            schools = dataset.schools.len(),
            production = config.production,
            commit = COMMIT,
            "listening"
        );
    }
    serve(listeners, router).await
}

/// Listens on every address `host` resolves to.
async fn bind(host: &str, port: u16) -> Result<Vec<TcpListener>, String> {
    let addresses = tokio::net::lookup_host((host, port))
        .await
        .map_err(|error| format!("could not resolve {host}: {error}"))?;
    let mut listeners = Vec::new();
    for address in addresses {
        match TcpListener::bind(address).await {
            Ok(listener) => listeners.push(listener),
            // `localhost` may include an IPv6 address on a system without IPv6.
            Err(error) => tracing::warn!(%address, %error, "could not listen"),
        }
    }
    if listeners.is_empty() {
        return Err(format!("could not listen on {host}:{port}"));
    }
    Ok(listeners)
}

/// Serves on every listener until a shutdown signal, then lets in-flight
/// requests finish.
async fn serve(listeners: Vec<TcpListener>, router: axum::Router) -> Result<(), String> {
    let (stop, stopped) = tokio::sync::watch::channel(());
    tokio::spawn(async move {
        shutdown_signal().await;
        let _ = stop.send(());
    });
    let mut servers = tokio::task::JoinSet::new();
    for listener in listeners {
        let mut stopped = stopped.clone();
        let service = router
            .clone()
            .into_make_service_with_connect_info::<SocketAddr>();
        servers.spawn(async move {
            axum::serve(listener, service)
                .with_graceful_shutdown(async move {
                    let _ = stopped.changed().await;
                })
                .await
        });
    }
    while let Some(result) = servers.join_next().await {
        result
            .map_err(|error| format!("server task failed: {error}"))?
            .map_err(|error| format!("server failed: {error}"))?;
    }
    Ok(())
}

fn load_dataset(dir: &std::path::Path) -> Result<Dataset, String> {
    Dataset::load(dir).map_err(|error| {
        if let LoadError::Invalid(diagnostics) = &error {
            let color = std::io::stderr().is_terminal();
            for diagnostic in diagnostics {
                eprintln!("{}", diagnostic.render(color));
            }
        }
        format!(
            "{error} (school data in {}, set by TIMING_DATA_DIR)",
            dir.display()
        )
    })
}

/// Resolves on SIGINT (Ctrl-C) or SIGTERM (systemd stopping the service).
async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("can listen for Ctrl-C");
    };
    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("can listen for SIGTERM")
            .recv()
            .await;
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
    tracing::info!("shutting down");
}
