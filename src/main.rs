use axum::{
    Router,
    routing::get,
    response::Html
};

use maud::html;

use tokio::net::TcpListener;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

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

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    init_tracing();

    let server_address = "localhost:8080";
    let listener = TcpListener::bind(server_address).await?;

    let template = html!{
        strong style="color: green" { "Welcome Home v" (HOME_VERSION) } 
    };

    let router = Router::new()
        .route("/", get( async move || { 
            Html(template.into_string())
        }))
        .layer(TraceLayer::new_for_http());

    tracing::info!("Serving Home @ v{HOME_VERSION} at http://{server_address}");
    axum::serve(listener, router).await?;

    Ok(())
}
