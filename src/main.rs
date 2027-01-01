use axum::{
    Router,
    routing::get,
};

use tokio::net::TcpListener;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

mod ui;
use ui::Profile;


static HOME_VERSION : &str = env!("CARGO_PKG_VERSION");
static DEFAULT_TRACE_FILTER : &str = "info,tower_http=debug";

fn init_tracing() {
    let filter = match std::env::var("RUST_LOG") {
        Ok(spec) => EnvFilter::try_new(&spec).unwrap_or_else(|err| {
            eprintln!("invalid RUST_LOG={spec:?}: {err}; using default");
            EnvFilter::new(DEFAULT_TRACE_FILTER) }),
        Err(_) => EnvFilter::new(DEFAULT_TRACE_FILTER),
    };

    tracing_subscriber::registry()
        .with(filter)
        .with(tracing_subscriber::fmt::layer())
        .init();
}

struct Config {
    server_address : String,
    profile_path : String,
}

impl Config {
    pub fn build() -> Self {
        Self {
            server_address: "0.0.0.0:3000".to_string(),
            profile_path: "resources/profile.yaml".to_string()
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    init_tracing();

    let cfg = Config::build();
    let listener = TcpListener::bind(&cfg.server_address).await?;

    let profile : Profile = {
        let data = tokio::fs::read_to_string(&cfg.profile_path)
            .await
            .expect("failed to read profile data");
        noyalib::from_str(&data)?
    };

    let home_page = ui::render_home_page(&profile);
    let router = Router::new()
        .route("/", get( async move || { 
            home_page
        }))
        .layer(TraceLayer::new_for_http());

    tracing::info!("Serving Home @ v{HOME_VERSION} at http://{}", cfg.server_address);
    axum::serve(listener, router).await?;

    Ok(())
}
