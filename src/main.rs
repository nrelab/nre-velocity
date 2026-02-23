use cli_accelerator::{App, Config};
use tracing_subscriber;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    tracing_subscriber::fmt::init();

    // Load configuration
    let config = Config::load()?;
    
    // Create and run the application
    let app = App::new(config).await?;
    app.run().await?;

    Ok(())
}
