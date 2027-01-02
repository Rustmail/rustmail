use crate::prelude::commands::*;
use crate::prelude::errors::*;
use crate::prelude::i18n::*;
use serenity::all::Attachment;

static MESSAGE: Argument = Argument::in_words("message", Text::ReplyContent, Text::ExampleReply);
static SNIPPET: Argument = Argument::in_words("snippet", Text::SnippetKey, Text::ExampleKeyword);
static ATTACHMENT: Argument = Argument::in_words("attachment", Text::ReplyFile, Text::ExampleFile);
static ANONYMOUS: Argument = Argument::switch("anonymous", "anonymous", Text::HideYourName);
static TYPED_REPLY: Argument =
    Argument::in_words("message", Text::TypedReplyContent, Text::ExampleReply);

pub static REPLY_ON_SLASH: Usage = Usage::new(
    "reply",
    &[
        OptionalInExample(&MESSAGE),
        Optional(&SNIPPET),
        Optional(&ATTACHMENT),
        Optional(&ANONYMOUS),
    ],
)
.only_on(Surfaces::SlashOnly);
pub static REPLY_ON_TEXT: Usage =
    Usage::new("reply", &[Required(&TYPED_REPLY)]).only_on(Surfaces::TextOnly);
pub static ANONREPLY: Usage =
    Usage::new("anonreply", &[Required(&TYPED_REPLY)]).only_on(Surfaces::TextOnly);

#[derive(Debug, Clone, Default)]
pub struct ReplyArgs {
    pub content: Option<String>,
    pub snippet: Option<String>,
    pub attachments: Vec<Attachment>,
    pub anonymous: bool,
}

pub fn parse_reply_text(args: &str, anonymous: bool) -> ModmailResult<ReplyArgs> {
    let snippet = args
        .strip_prefix("{{")
        .and_then(|s| s.strip_suffix("}}"))
        .map(|key| key.trim().to_string());

    Ok(ReplyArgs {
        content: (snippet.is_none() && !args.is_empty()).then(|| args.to_string()),
        snippet,
        attachments: Vec::new(),
        anonymous,
    })
}

pub fn parse_reply_slash(options: &SlashOptions) -> ModmailResult<ReplyArgs> {
    let args = ReplyArgs {
        content: options.string("message").map(str::to_string),
        snippet: options.string("snippet").map(str::to_string),
        attachments: options
            .attachment("attachment")
            .cloned()
            .into_iter()
            .collect(),
        anonymous: options.boolean("anonymous").unwrap_or(false),
    };
    if args.content.is_none() && args.snippet.is_none() && args.attachments.is_empty() {
        return Err(REPLY_ON_SLASH.error(Text::NothingToSend, Text::MessageSnippetOrFile));
    }
    Ok(args)
}

pub fn nothing_typed_to_send(anonymous: bool) -> ModmailError {
    let usage = if anonymous {
        &ANONREPLY
    } else {
        &REPLY_ON_TEXT
    };
    usage.missing(&TYPED_REPLY)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::*;

    #[test]
    fn text_message() {
        let args = parse_reply_text("hello\nsecond line", false).unwrap();
        assert_eq!(args.content.as_deref(), Some("hello\nsecond line"));
        assert_eq!(args.snippet, None);
        assert!(!args.anonymous);
    }

    #[test]
    fn text_snippet() {
        let args = parse_reply_text("{{ welcome }}", true).unwrap();
        assert_eq!(args.snippet.as_deref(), Some("welcome"));
        assert_eq!(args.content, None);
        assert!(args.anonymous);
    }

    #[test]
    fn text_empty_leaves_content_to_attachments() {
        let args = parse_reply_text("", false).unwrap();
        assert_eq!(args.content, None);
        assert_eq!(args.snippet, None);
    }

    #[test]
    fn slash_options() {
        let options = SlashOptions::default()
            .with("message", OptionValue::String("hi".into()))
            .with("snippet", OptionValue::String("faq".into()))
            .with("anonymous", OptionValue::Boolean(true));
        let args = parse_reply_slash(&options).unwrap();
        assert_eq!(args.content.as_deref(), Some("hi"));
        assert_eq!(args.snippet.as_deref(), Some("faq"));
        assert!(args.anonymous);
        assert!(args.attachments.is_empty());
    }
    #[test]
    fn slash_without_anything_to_send() {
        let only_anonymous = SlashOptions::default().with("anonymous", OptionValue::Boolean(true));
        assert_eq!(
            told(parse_reply_slash(&only_anonymous)),
            "There is nothing to send."
        );
    }
}
