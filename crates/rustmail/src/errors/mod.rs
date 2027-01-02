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
    use crate::{command_error, database_error, message_error, permission_error, validation_error};
    use std::error::Error;
    use std::iter::successors;

    pub fn permission_denied() -> ModmailError {
        permission_error!(InsufficientPermissions)
    }

    pub fn invalid_command() -> ModmailError {
        command_error!(InvalidFormat)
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

    pub fn missing_ticket_status(thread_id: &str) -> ModmailError {
        ModmailError::Database(DatabaseError::NotFound(format!(
            "status of ticket {thread_id}"
        )))
    }

    pub fn ok_or_logged<Success>(result: ModmailResult<Success>) -> Option<Success> {
        result.inspect_err(|error| eprintln!("{error}")).ok()
    }

    pub fn found_or_logged<Found>(result: ModmailResult<Option<Found>>) -> Option<Found> {
        ok_or_logged(result).flatten()
    }

    pub fn failed_to<Cause>(step: &str) -> impl FnOnce(Cause) -> ModmailError
    where
        Cause: Into<Box<dyn Error + Send + Sync>>,
    {
        move |cause| {
            let cause = with_its_causes(cause.into().as_ref());
            ModmailError::Generic(format!("Failed to {step}: {cause}"))
        }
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
