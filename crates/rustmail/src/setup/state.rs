use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::sync::mpsc::Sender;

#[derive(Debug, Clone, PartialEq)]
pub enum SetupStep {
    Token,
    Review,
}

#[derive(Debug)]
pub struct SetupState {
    pub step: SetupStep,
    pub shutdown_tx: Option<Sender<()>>,
    pub token: String,
    pub panel_url: Option<String>,
    pub api_port: Option<u16>,
}

impl SetupState {
    pub fn new() -> Self {
        Self {
            step: SetupStep::Token,
            shutdown_tx: None,
            token: uuid::Uuid::new_v4().simple().to_string(),
            panel_url: None,
            api_port: None,
        }
    }
}

pub type SharedSetupState = Arc<Mutex<SetupState>>;

pub fn new_setup_state() -> SharedSetupState {
    Arc::new(Mutex::new(SetupState::new()))
}
