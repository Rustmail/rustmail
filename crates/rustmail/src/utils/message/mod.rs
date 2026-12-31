pub mod message_builder;
pub mod pings;
pub mod reply_intent;

pub mod ui_components;

pub mod ui {
    use super::ui_components::ModalBuilder;
    pub fn modal(id: impl Into<String>, title: impl Into<String>) -> ModalBuilder {
        ModalBuilder::new(id, title)
    }
}

pub use message_builder::*;
pub use pings::*;
pub use reply_intent::*;
pub use ui::*;
