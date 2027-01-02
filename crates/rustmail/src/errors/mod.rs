pub mod dictionary;
pub mod handler;
pub mod notice;
pub mod types;
pub mod undelivered;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod wording_tests;

pub use dictionary::*;
pub use handler::*;
pub use notice::*;
pub use types::*;
pub use undelivered::*;

pub mod common {
    use super::*;
    use std::error::Error;
    use std::iter::successors;

    pub fn unreadable_command() -> ModmailError {
        ModmailError::Command(CommandError::Unreadable)
    }

    pub fn message_not_found(entity: &str) -> ModmailError {
        ModmailError::Message(MessageError::MessageNotFound(entity.to_string()))
    }

    pub fn missing_ticket_status(thread_id: &str) -> ModmailError {
        ModmailError::Database(DatabaseError::NotFound(format!(
            "status of ticket {thread_id}"
        )))
    }

    pub fn database_connection_failed() -> ModmailError {
        ModmailError::Database(DatabaseError::ConnectionFailed)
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

    pub fn ok_or_logged<Success>(result: ModmailResult<Success>) -> Option<Success> {
        result.inspect_err(|error| eprintln!("{error}")).ok()
    }

    pub fn found_or_logged<Found>(result: ModmailResult<Option<Found>>) -> Option<Found> {
        ok_or_logged(result).flatten()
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
