use crate::prelude::commands::*;
use crate::prelude::errors::*;
use crate::prelude::i18n::*;

static CANCEL: Argument = Argument::switch("cancel", "cancel", Text::CancelTheAlert);

pub static ALERT: Usage = Usage::new("alert", &[OptionalInExample(&CANCEL)]);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlertAction {
    Set,
    Cancel,
}

pub fn parse_alert_text(args: &str) -> ModmailResult<AlertAction> {
    match args.to_lowercase().as_str() {
        "" => Ok(AlertAction::Set),
        "cancel" | "c" => Ok(AlertAction::Cancel),
        _ => Err(ALERT.error(
            Text::NotUnderstood {
                typed: args.to_string(),
            },
            Text::NothingOr { keyword: "cancel" },
        )),
    }
}

pub fn parse_alert_slash(options: &SlashOptions) -> ModmailResult<AlertAction> {
    Ok(if options.boolean("cancel").unwrap_or(false) {
        AlertAction::Cancel
    } else {
        AlertAction::Set
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_actions() {
        assert_eq!(parse_alert_text("").unwrap(), AlertAction::Set);
        assert_eq!(parse_alert_text("cancel").unwrap(), AlertAction::Cancel);
        assert_eq!(parse_alert_text("C").unwrap(), AlertAction::Cancel);
        assert!(parse_alert_text("check").is_err());
    }

    #[test]
    fn slash_cancel_flag() {
        let cancel = SlashOptions::default().with("cancel", OptionValue::Boolean(true));
        assert_eq!(parse_alert_slash(&cancel).unwrap(), AlertAction::Cancel);
        assert_eq!(
            parse_alert_slash(&SlashOptions::default()).unwrap(),
            AlertAction::Set
        );
    }
}
