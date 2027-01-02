use crate::prelude::commands::*;
use crate::prelude::errors::*;
use crate::prelude::i18n::*;
use std::str::FromStr;
use strum::{EnumString, VariantNames};

static MODE: Argument = Argument::new(
    "mode",
    Text::OneOf {
        choices: PresenceMode::VARIANTS,
    },
    "online",
);

pub static STATUS: Usage = Usage::new("status", &[Required(&MODE)]);

#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumString, VariantNames)]
#[strum(serialize_all = "snake_case")]
pub enum PresenceMode {
    Online,
    Idle,
    Dnd,
    Invisible,
    Maintenance,
}

pub fn parse_status_text(args: &str) -> ModmailResult<PresenceMode> {
    if args.is_empty() {
        return Err(STATUS.missing(&MODE));
    }
    PresenceMode::from_str(args).map_err(|_| {
        let typed = args.to_string();
        STATUS.wrong(&MODE, Text::NotAStatus { typed })
    })
}

pub fn parse_status_slash(options: &SlashOptions) -> ModmailResult<PresenceMode> {
    parse_status_text(options.string("mode").unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::*;

    #[test]
    fn modes() {
        assert_eq!(parse_status_text("dnd").unwrap(), PresenceMode::Dnd);
        assert_eq!(
            parse_status_text("maintenance").unwrap(),
            PresenceMode::Maintenance
        );
    }

    #[test]
    fn missing_and_unknown_modes() {
        let missing = "The argument `mode` is missing.";
        assert_eq!(told(parse_status_text("")), missing);
        assert_eq!(told(parse_status_slash(&SlashOptions::default())), missing);
        assert_eq!(told(parse_status_text("busy")), "`busy` is not a status.");
    }
}
