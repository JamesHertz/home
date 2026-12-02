pub mod server;
pub mod cli;
pub mod frontend;
pub mod api;
pub use frontend::profile as profile;

pub static HOME_VERSION : &str = env!("CARGO_PKG_VERSION");
pub use server::run_server;

