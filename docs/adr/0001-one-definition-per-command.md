# One definition per Command, for both Surfaces

Every Command used to be written twice, once for slash and once for text, and the two copies drifted: broken aliases, different error handling, an invalid `/close` duration that closed the ticket at once. Since PR #520, a Command is defined once through the `Command` trait: a pure parser per Surface produces the same typed arguments, and a single `run` holds the behaviour. The dispatchers own everything around `run`: the staff and maintenance checks, deferring slash commands, and showing errors.

## Considered Options

- **`Invocation` as a trait**, so that `run` could be tested with a fake. Rejected: commands still need serenity's `Context` for their other calls, so a fake would not make them testable.
- **A declarative description of the arguments**, generating both parsers. Rejected: the text grammars are too different from one command to the next.

## Consequences

- A command never defers and never sends its own error message: it returns an error.
- The parsers are unit-tested. `run` is tested by hand on Discord.

## Update, 2027-01-01: arguments are described, for display only

Usage errors, slash options and help must show the same usage, so each Command also describes its arguments: their name, what is expected and an example. The description never generates a parser, for the reason given above. A test runs every example through the real parser of its Surface, so that the two can't drift apart.
