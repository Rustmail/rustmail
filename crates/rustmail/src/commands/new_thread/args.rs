use crate::prelude::commands::*;
use crate::prelude::errors::*;
use crate::prelude::i18n::*;
use crate::prelude::utils::*;
use serenity::all::UserId;

static USER: Argument = Argument::new("user_id", Text::UserIdOrMention, EXAMPLE_ID);

pub static NEW_THREAD: Usage = Usage::new("new_thread", &[Required(&USER)]);

pub fn parse_new_thread_text(args: &str) -> ModmailResult<UserId> {
    if args.is_empty() {
        return Err(NEW_THREAD.missing(&USER));
    }
    parse_user_id(args).ok_or_else(|| {
        let typed = args.to_string();
        NEW_THREAD.wrong(&USER, Text::NotAUserId { typed })
    })
}

pub fn parse_new_thread_slash(options: &SlashOptions) -> ModmailResult<UserId> {
    if let Some(user) = options.user("user_id") {
        return Ok(user);
    }
    match options.target() {
        Some(SlashTarget::User(user)) => Ok(*user),
        _ => Err(NEW_THREAD.missing(&USER)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_user() {
        assert_eq!(parse_new_thread_text("<@!9>").unwrap(), UserId::new(9));
        assert!(parse_new_thread_text("").is_err());
        assert!(parse_new_thread_text("bob").is_err());
    }

    #[test]
    fn slash_option_or_context_menu_target() {
        let option = SlashOptions::default().with("user_id", OptionValue::User(UserId::new(1)));
        assert_eq!(parse_new_thread_slash(&option).unwrap(), UserId::new(1));

        let menu = SlashOptions::default().with_target(SlashTarget::User(UserId::new(2)));
        assert_eq!(parse_new_thread_slash(&menu).unwrap(), UserId::new(2));

        assert!(parse_new_thread_slash(&SlashOptions::default()).is_err());
    }
}
