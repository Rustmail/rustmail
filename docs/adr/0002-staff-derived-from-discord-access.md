# Staff is derived from Discord access

Commands are reserved to Staff, but no setting says who Staff are. In dual mode they are the members of the staff guild, in single mode the members who can view the inbox category, and Super admins always count (PR #495). This needs no extra configuration, and it matches who can already see the tickets.

## Consequences

- Changing who can view the inbox category in single mode, or who is in the staff guild in dual mode, changes who can run Commands.
- Ticket access does not make someone Staff.
- Non-staff should see as little of the bot as possible: their text commands are ignored silently, and their slash commands get a reply only they can see.
