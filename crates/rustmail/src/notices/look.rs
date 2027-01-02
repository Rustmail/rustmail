use super::{Notice, NoticeButton};
use crate::prelude::i18n::*;
use serenity::all::{
    Colour, CreateActionRow, CreateButton, CreateEmbed, CreateEmbedFooter,
    CreateInteractionResponseFollowup, CreateMessage,
};

const GREY: Colour = Colour::new(0x99aab5);
const YELLOW: Colour = Colour::new(0xf0b232);
const ORANGE: Colour = Colour::new(0xe67e22);
const RED: Colour = Colour::new(0xed4245);

const BUTTONS_PER_ROW: usize = 5;

enum Look {
    Line {
        headline: String,
        small_text: String,
    },
    Embed {
        colour: Colour,
        headline: String,
        body: Vec<String>,
        footer: Option<String>,
    },
}

impl Notice {
    #[expect(
        clippy::disallowed_methods,
        reason = "the one place that turns a Notice into a Discord message"
    )]
    pub fn to_message(&self, language: Language) -> CreateMessage {
        let message = match self.look(language).into_parts() {
            Parts::Content(content) => CreateMessage::new().content(content),
            Parts::Embed(embed) => CreateMessage::new().embed(*embed),
        };
        match self.buttons() {
            [] => message,
            buttons => message.components(button_rows(buttons, language)),
        }
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "the one place that turns a Notice into a Discord message"
    )]
    pub fn to_private_followup(&self, language: Language) -> CreateInteractionResponseFollowup {
        let followup = CreateInteractionResponseFollowup::new().ephemeral(true);
        let followup = match self.look(language).into_parts() {
            Parts::Content(content) => followup.content(content),
            Parts::Embed(embed) => followup.embed(*embed),
        };
        match self.buttons() {
            [] => followup,
            buttons => followup.components(button_rows(buttons, language)),
        }
    }

    fn look(&self, language: Language) -> Look {
        let write = |text: &Text| text.in_language(language);
        let paragraph = |texts: &[Text]| texts.iter().map(write).collect::<Vec<_>>().join(" ");

        match self {
            Notice::Confirmation { headline, details } => Look::Line {
                headline: write(headline),
                small_text: paragraph(details),
            },
            Notice::Information {
                headline,
                details,
                list,
                buttons,
            } if list.is_empty() && buttons.is_empty() => Look::Line {
                headline: write(headline),
                small_text: paragraph(details),
            },
            Notice::Information {
                headline,
                details,
                list,
                ..
            } => Look::Embed {
                colour: GREY,
                headline: write(headline),
                body: [paragraph(details)]
                    .into_iter()
                    .chain(list.iter().map(write))
                    .collect(),
                footer: None,
            },
            Notice::Warning {
                headline, details, ..
            } => Look::Embed {
                colour: YELLOW,
                headline: format!("⚠️ {}", write(headline)),
                body: vec![paragraph(details)],
                footer: None,
            },
            Notice::UsageError {
                headline,
                expected,
                usage,
                example,
            } => Look::Embed {
                colour: ORANGE,
                headline: format!("✏️ {}", write(headline)),
                body: vec![
                    write(&Text::Expected {
                        what: Box::new(expected.clone()),
                    }),
                    write(&Text::Usage {
                        usage: usage.clone(),
                    }),
                    write(&Text::Example {
                        example: example.clone(),
                    }),
                ],
                footer: None,
            },
            Notice::UsageHint { hint } => {
                let (headline, body) = hint.split_once('\n').unwrap_or((hint, ""));
                Look::Embed {
                    colour: ORANGE,
                    headline: format!("✏️ {headline}"),
                    body: vec![body.trim().to_string()],
                    footer: None,
                }
            }
            Notice::Refusal { headline, details } => Look::Embed {
                colour: ORANGE,
                headline: format!("🚫 {}", write(headline)),
                body: vec![paragraph(details)],
                footer: None,
            },
            Notice::UnexpectedError {
                headline,
                details,
                reference_code,
            } => Look::Embed {
                colour: RED,
                headline: format!("❌ {}", write(headline)),
                body: vec![paragraph(details)],
                footer: Some(write(&Text::ReferenceCode {
                    code: reference_code.clone(),
                })),
            },
        }
    }

    fn buttons(&self) -> &[NoticeButton] {
        match self {
            Notice::Information { buttons, .. } | Notice::Warning { buttons, .. } => buttons,
            Notice::Confirmation { .. }
            | Notice::UsageError { .. }
            | Notice::UsageHint { .. }
            | Notice::Refusal { .. }
            | Notice::UnexpectedError { .. } => &[],
        }
    }
}

enum Parts {
    Content(String),
    Embed(Box<CreateEmbed>),
}

impl Look {
    #[expect(
        clippy::disallowed_methods,
        reason = "the one place that turns a Notice into a Discord message"
    )]
    fn into_parts(self) -> Parts {
        match self {
            Look::Line {
                headline,
                small_text,
            } => {
                let small_lines = small_text.lines().map(|line| format!("-# {line}"));
                Parts::Content(joined([headline].into_iter().chain(small_lines)))
            }
            Look::Embed {
                colour,
                headline,
                body,
                footer,
            } => {
                let lines = [bold_sentence(&headline)]
                    .into_iter()
                    .chain(body.into_iter().filter(|line| !line.is_empty()));
                let embed = CreateEmbed::new().colour(colour).description(joined(lines));
                Parts::Embed(Box::new(match footer {
                    Some(footer) => embed.footer(CreateEmbedFooter::new(footer)),
                    None => embed,
                }))
            }
        }
    }
}

fn joined(lines: impl Iterator<Item = String>) -> String {
    lines.collect::<Vec<_>>().join("\n")
}

#[expect(
    clippy::disallowed_methods,
    reason = "the one place that turns a Notice into a Discord message"
)]
fn button_rows(buttons: &[NoticeButton], language: Language) -> Vec<CreateActionRow> {
    let buttons: Vec<_> = buttons
        .iter()
        .map(|button| {
            CreateButton::new(&button.custom_id)
                .label(button.label.in_language(language))
                .style(button.style)
        })
        .collect();
    buttons
        .chunks(BUTTONS_PER_ROW)
        .map(|row| CreateActionRow::Buttons(row.to_vec()))
        .collect()
}
