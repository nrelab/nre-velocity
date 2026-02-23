//! NRE Velocity TUI - Terminal User Interface
//! 
//! The high-performance terminal interface for NRE Velocity.
//! Provides keyboard-driven workflow acceleration with real-time
//! job management and intelligent command suggestions.

use nre_velocity::tui::TuiApp;
use tracing::{error, info};
use tracing_subscriber;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    tracing_subscriber::fmt::init();
    
    info!("Starting NRE Velocity TUI");
    
    // Create and run TUI application
    let mut app = TuiApp::new().await?;
    
    if let Err(e) = app.run().await {
        error!("TUI application error: {}", e);
        return Err(e);
    }
    
    info!("NRE Velocity TUI shutdown complete");
    Ok(())
}
