# One binary for the bot, the API and the panel

Rustmail ships as a single binary holding the Discord bot, the HTTP API and the web panel. The reason is simplicity: you run one binary and everything works. The bot can stop and restart inside the process, so the panel stays available when the bot is off.

The panel is written with Yew. The whole project was meant to be in Rust, so TypeScript was not considered, and Yew was chosen because it seemed simple.

## Considered Options

- **Dioxus** for the panel. Rejected because it was judged a bit complicated. In hindsight, the maintainer thinks this judgement was wrong. This does not mean a migration is planned.
