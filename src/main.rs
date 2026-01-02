mod models;
mod handlers;
mod router;

use clap::Parser;
use std::net::SocketAddr;
use tokio::net::TcpListener;
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::models::StationData;
use crate::router::{create_router, AppState};

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Path to the stations YAML file
    #[arg(short, long, default_value = "my_stations.yaml")]
    stations: String,

    /// Port to listen on
    #[arg(short, long, default_value_t = 80)]
    port: u16,
}

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "ygocast=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    info!("######################################");
    info!("#             rustYcast              #");
    info!("#              ~ 0.1.0 ~             #");
    info!("# ---------------------------------- #");
    info!("# easy Webradio Index                #");
    info!("# for YAMAHA RX-V*** receivers       #");
    info!("######################################");

    // Parse CLI args
    let args = Args::parse();
    info!("Loading stations from: {}", args.stations);

    // Load stations from YAML
    let station_data = StationData::from_yaml(&args.stations)
        .expect("Failed to load stations file");
    
    info!("Loaded {} directories", station_data.directories.len());
    
    // Create application state
    let state = AppState {
        stations: station_data,
    };

    // Create router
    let app = create_router(state);

    // Start server
    let addr = SocketAddr::from(([0, 0, 0, 0], args.port));
    info!("Listening on port {}", args.port);
    
    let listener = TcpListener::bind(&addr)
        .await
        .expect("Failed to bind to address");
    
    axum::serve(listener, app)
        .await
        .expect("Server failed");
}