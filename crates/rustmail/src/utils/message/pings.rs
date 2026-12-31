use serenity::all::{CreateAllowedMentions, HttpBuilder, RoleId, UserId};

pub fn discord_http(token: &str) -> HttpBuilder {
    HttpBuilder::new(token).default_allowed_mentions(CreateAllowedMentions::new())
}

pub fn allowed_pings(text: &str, users: &[UserId], roles: &[RoleId]) -> CreateAllowedMentions {
    let users = users.iter().filter(|id| text.contains(&format!("<@{id}>")));
    let roles = roles
        .iter()
        .filter(|id| text.contains(&format!("<@&{id}>")));
    CreateAllowedMentions::new().users(users).roles(roles)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::FakeDiscord;
    use serde_json::json;
    use serenity::all::{CreateMessage, EditMessage};

    #[tokio::test]
    async fn text_sent_by_the_bot_pings_nobody_by_default() {
        let discord = FakeDiscord::start().await;
        let channel = discord.add_ticket_channel(None);
        let http = discord_http("token")
            .proxy(&discord.url)
            .ratelimiter_disabled(true)
            .build();
        let text = "@everyone <@&2> <@3>";

        let mut message = channel
            .send_message(&http, CreateMessage::new().content(text))
            .await
            .expect("send");
        message
            .edit(&http, EditMessage::new().content(text))
            .await
            .expect("edit");

        let written = discord.written_messages();
        assert_eq!(written.len(), 2);
        for message in written {
            assert_eq!(message["content"], text);
            assert_eq!(
                message["allowed_mentions"],
                json!({ "parse": [], "users": [], "roles": [] })
            );
        }
    }

    fn pings(text: &str, users: &[u64], roles: &[u64]) -> serde_json::Value {
        let users: Vec<UserId> = users.iter().copied().map(UserId::new).collect();
        let roles: Vec<RoleId> = roles.iter().copied().map(RoleId::new).collect();
        serde_json::to_value(allowed_pings(text, &users, &roles)).expect("allowed mentions")
    }

    #[test]
    fn only_the_chosen_users_and_roles_are_pinged() {
        assert_eq!(
            pings("<@1> <@&2> @everyone <@3> <@&4>", &[1], &[2]),
            json!({ "parse": [], "users": ["1"], "roles": ["2"] })
        );
    }

    #[test]
    fn a_role_ping_does_not_list_every_member_of_the_role() {
        let members: Vec<u64> = (1000..1150).collect();

        assert_eq!(
            pings("Reminder for <@&2>", &members, &[2]),
            json!({ "parse": [], "users": [], "roles": ["2"] })
        );
    }
}
