use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Deserialize, Serialize, Clone, PartialEq)]
pub struct ErrorHandlingConfig {
    pub auto_delete_error_messages: bool,
    pub error_message_ttl: Option<u64>,
}
