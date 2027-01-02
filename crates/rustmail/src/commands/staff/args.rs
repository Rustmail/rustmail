use crate::prelude::commands::*;
use crate::prelude::errors::*;
use crate::prelude::i18n::*;
use crate::prelude::utils::*;
use serenity::all::{RoleId, UserId};

static TARGET: Argument = Argument::new("target", Text::MemberOrRole, EXAMPLE_ID);

pub static ADDMOD: Usage = Usage::new("addmod", &[Required(&TARGET)]);
pub static DELMOD: Usage = Usage::new("delmod", &[Required(&TARGET)]);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StaffTarget {
    User(UserId),
    Role(RoleId),
    UserOrRole(u64),
}

pub fn parse_staff_target_text(args: &str, usage: &'static Usage) -> ModmailResult<StaffTarget> {
    let invalid_target = |typed: &str| {
        let typed = typed.to_string();
        usage.wrong(&TARGET, Text::NotAMemberOrRole { typed })
    };
    let typed = usage.given(args, &TARGET)?;
    let args = typed.as_str();
    if let Some(role) = args
        .strip_prefix("<@&")
        .and_then(|mention| mention.strip_suffix('>'))
    {
        return role
            .parse::<u64>()
            .ok()
            .filter(|&id| id != 0)
            .map(|id| StaffTarget::Role(RoleId::new(id)))
            .ok_or_else(|| invalid_target(args));
    }
    if args.starts_with("<@") {
        return parse_user_id(args)
            .map(StaffTarget::User)
            .ok_or_else(|| invalid_target(args));
    }
    args.parse::<u64>()
        .ok()
        .filter(|&id| id != 0)
        .map(StaffTarget::UserOrRole)
        .ok_or_else(|| invalid_target(args))
}

pub fn parse_staff_target_slash(
    options: &SlashOptions,
    usage: &'static Usage,
) -> ModmailResult<StaffTarget> {
    if let Some(user) = options.user("target") {
        return Ok(StaffTarget::User(user));
    }
    if let Some(role) = options.role("target") {
        return Ok(StaffTarget::Role(role));
    }
    match options.target() {
        Some(SlashTarget::User(user)) => Ok(StaffTarget::User(*user)),
        _ => Err(usage.missing(&TARGET)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_mentions() {
        assert_eq!(
            parse_staff_target_text("<@42>", &ADDMOD).unwrap(),
            StaffTarget::User(UserId::new(42))
        );
        assert_eq!(
            parse_staff_target_text("<@!42>", &ADDMOD).unwrap(),
            StaffTarget::User(UserId::new(42))
        );
        assert_eq!(
            parse_staff_target_text("<@&42>", &ADDMOD).unwrap(),
            StaffTarget::Role(RoleId::new(42))
        );
    }

    #[test]
    fn text_bare_id_is_resolved_later() {
        assert_eq!(
            parse_staff_target_text("42", &ADDMOD).unwrap(),
            StaffTarget::UserOrRole(42)
        );
    }

    #[test]
    fn text_rejects_missing_and_invalid_targets() {
        for args in ["", "bob", "<@&x>", "<@x>", "0"] {
            assert!(parse_staff_target_text(args, &ADDMOD).is_err(), "{args:?}");
        }
    }

    #[test]
    fn slash_user_role_or_context_menu_target() {
        let user = SlashOptions::default().with("target", OptionValue::User(UserId::new(1)));
        assert_eq!(
            parse_staff_target_slash(&user, &ADDMOD).unwrap(),
            StaffTarget::User(UserId::new(1))
        );

        let role = SlashOptions::default().with("target", OptionValue::Role(RoleId::new(2)));
        assert_eq!(
            parse_staff_target_slash(&role, &ADDMOD).unwrap(),
            StaffTarget::Role(RoleId::new(2))
        );

        let menu = SlashOptions::default().with_target(SlashTarget::User(UserId::new(3)));
        assert_eq!(
            parse_staff_target_slash(&menu, &ADDMOD).unwrap(),
            StaffTarget::User(UserId::new(3))
        );

        assert!(parse_staff_target_slash(&SlashOptions::default(), &ADDMOD).is_err());
    }
}
