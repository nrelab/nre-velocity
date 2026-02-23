//! NRE Velocity Desktop GUI
//! 
//! The modern desktop interface for NRE Velocity.
//! Provides a rich graphical experience with real-time collaboration,
//! AI-powered assistance, and advanced workflow management.

use nre_velocity::gui::GuiApp;
use tracing::{error, info};
use tracing_subscriber;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    tracing_subscriber::fmt::init();
    
    info!("Starting NRE Velocity Desktop GUI");
    
    // Create and run GUI application
    let app = GuiApp::new().await?;
    
    if let Err(e) = app.run().await {
        error!("GUI application error: {}", e);
        return Err(e);
    }
    
    info!("NRE Velocity Desktop GUI shutdown complete");
    Ok(())
}
