use crate::prelude::commands::*;
use crate::prelude::errors::*;
use crate::prelude::i18n::*;
use std::fmt::Debug;

pub fn usage_error<Args: Debug>(result: ModmailResult<Args>) -> UsageError {
    match result {
        Err(ModmailError::Command(CommandError::WrongUsage(error))) => error,
        other => panic!("expected a usage error, got {other:?}"),
    }
}

pub fn told<Args: Debug>(result: ModmailResult<Args>) -> String {
    usage_error(result).headline.in_language(Language::English)
}
