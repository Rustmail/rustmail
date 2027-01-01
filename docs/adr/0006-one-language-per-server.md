# One language per server

Everything Rustmail writes on Discord is in the server's language, `default_language`, for Staff and Users alike. We rejected following each person's Discord language: Discord gives it for slash commands, buttons and forms, but never for text commands or DMs, so the same person would get two languages depending on the Surface. A Ticket's channel is also shared, and its Transcript would mix languages.

## Consequences

- The panel is not concerned: it follows its reader's language.
- A language is offered only once it is complete. There is no fallback language, because falling back mixes two languages in one place.
- Discord's relative dates ("2 hours ago") are written in the reader's language, so Rustmail writes durations itself and uses only numeric dates.
