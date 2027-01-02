pub mod dictionary;
pub mod handler;
pub mod types;

#[cfg(test)]
mod tests;

pub use dictionary::*;
pub use handler::*;
pub use types::*;

pub mod common {
    use super::*;
    use crate::{
        command_error, database_error, message_error, permission_error, thread_error,
        validation_error,
    };
    use std::error::Error;
    use std::iter::successors;

    pub fn permission_denied() -> ModmailError {
        permission_error!(InsufficientPermissions)
    }

    pub fn invalid_command() -> ModmailError {
        command_error!(InvalidFormat)
    }

    pub fn thread_not_found() -> ModmailError {
        thread_error!(ThreadNotFound)
    }

    pub fn message_not_found(entity: &str) -> ModmailError {
        message_error!(MessageNotFound, entity)
    }

    pub fn database_connection_failed() -> ModmailError {
        database_error!(ConnectionFailed)
    }

    pub fn validation_failed(reason: &str) -> ModmailError {
        validation_error!(InvalidInput, reason)
    }

    pub fn with_its_causes(error: &(dyn Error + 'static)) -> String {
        successors(error.source(), |cause| (*cause).source()).fold(
            error.to_string(),
            |explained, cause| {
                let cause = cause.to_string();
                if explained.contains(&cause) {
                    explained
                } else {
                    format!("{explained}: {cause}")
                }
            },
        )
    }

    pub fn discord_error_code(error: &serenity::Error) -> Option<isize> {
        match error {
            serenity::Error::Http(serenity::http::HttpError::UnsuccessfulRequest(response)) => {
                Some(response.error.code)
            }
            _ => None,
        }
    }
}

pub use common::*;
