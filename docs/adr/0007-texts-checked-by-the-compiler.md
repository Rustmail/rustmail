# Texts are checked by the compiler

Every text shown on Discord is a variant of a Rust enum that carries its parameters, and each language is a function that must handle every variant. Texts used to be looked up by a string key in a dictionary, and keys went missing, parameters differed between languages and nobody noticed. We rejected translation files (JSON, Fluent) because the same mistakes would only show up in tests or on Discord.

## Consequences

- A missing translation does not compile, and an unused parameter fails clippy in CI.
- A new text must be written in every language at once.
- Translators edit Rust files, so tools such as Weblate can't be used.
- Clippy forbids passing text directly to Discord's buttons, embeds, forms and commands, so that no text skips translation.
