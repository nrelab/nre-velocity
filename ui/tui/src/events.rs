use crossterm::event::{Event as CrosstermEvent, KeyCode, KeyEvent, KeyModifiers};
use std::sync::mpsc;
use tokio::sync::mpsc as tokio_mpsc;

#[derive(Debug, Clone, PartialEq)]
pub enum TuiEvent {
    Key(KeyEvent),
    Mouse(crossterm::event::MouseEvent),
    Resize(u16, u16),
    FocusGained,
    FocusLost,
    Paste(String),
    Quit,
    Refresh,
    AppEvent(AppEvent),
}

#[derive(Debug, Clone, PartialEq)]
pub enum AppEvent {
    RunCommand(String),
    CancelJob(String),
    SwitchTab(Tab),
    ToggleSearch,
    SearchQuery(String),
    ClearOutput,
    SaveSession,
    LoadSession,
    ShowHelp,
    ShowCommandPalette,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Tab {
    Output,
    Jobs,
    History,
    Settings,
}

pub struct EventHandler {
    sender: tokio_mpsc::UnboundedSender<TuiEvent>,
    receiver: tokio_mpsc::UnboundedReceiver<TuiEvent>,
}

impl EventHandler {
    pub fn new() -> Self {
        let (sender, receiver) = tokio_mpsc::unbounded_channel();
        Self { sender, receiver }
    }

    pub fn sender(&self) -> tokio_mpsc::UnboundedSender<TuiEvent> {
        self.sender.clone()
    }

    pub async fn next(&mut self) -> Option<TuiEvent> {
        self.receiver.recv().await
    }

    pub async fn run(&self) -> Result<(), Box<dyn std::error::Error>> {
        let sender = self.sender.clone();
        
        tokio::spawn(async move {
            loop {
                match crossterm::event::read() {
                    Ok(crossterm_event) => {
                        let event = match crossterm_event {
                            CrosstermEvent::Key(key) => TuiEvent::Key(key),
                            CrosstermEvent::Mouse(mouse) => TuiEvent::Mouse(mouse),
                            CrosstermEvent::Resize(x, y) => TuiEvent::Resize(x, y),
                            CrosstermEvent::FocusGained => TuiEvent::FocusGained,
                            CrosstermEvent::FocusLost => TuiEvent::FocusLost,
                            CrosstermEvent::Paste(s) => TuiEvent::Paste(s),
                        };
                        
                        if let TuiEvent::Key(key) = &event {
                            if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
                                let _ = sender.send(TuiEvent::Quit);
                                break;
                            }
                        }
                        
                        let _ = sender.send(event);
                    }
                    Err(e) => {
                        eprintln!("Error reading event: {}", e);
                    }
                }
            }
        });

        Ok(())
    }
}

impl Default for EventHandler {
    fn default() -> Self {
        Self::new()
    }
}
