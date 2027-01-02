#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Surface {
    Slash,
    Text { prefix: String },
}

impl Surface {
    pub fn command(&self, command: &str) -> String {
        self.command_written(command, command)
    }

    pub fn command_written(&self, on_slash: &str, on_text: &str) -> String {
        match self {
            Surface::Slash => format!("/{on_slash}"),
            Surface::Text { prefix } => format!("{prefix}{on_text}"),
        }
    }
}
