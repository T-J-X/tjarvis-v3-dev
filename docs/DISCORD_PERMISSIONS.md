# Discord Permissions

Doctor must check required scopes, gateway intents, role hierarchy, and module permissions before live Discord writes.

Initial required scopes:

- `bot`
- `applications.commands`

Translation Mesh milestone gateway intents:

- `GUILDS`
- `GUILD_MESSAGES`
- `GUILD_MESSAGE_REACTIONS`
- `GUILD_WEBHOOKS`
- `MESSAGE_CONTENT`

`GUILD_MEMBERS` remains enabled by default for the broader V3 roadmap, but Translation Mesh specifically depends on message content, visible guild channels, webhook management, and reaction events.

Translation Mesh milestone invite permissions:

- View Channels
- Send Messages
- Embed Links
- Attach Files
- Read Message History
- Manage Webhooks
- Add Reactions
- Use External Emojis
- Use Slash Commands

Do not require Administrator for the milestone invite. Later modules may require additional permissions such as Manage Messages, Manage Roles, Moderate Members, or Manage Events, and Doctor must report those separately before live use.

Privileged intents to enable in the Discord Developer Portal for V3 testing:

- Message Content Intent
- Server Members Intent

Doctor should explain likely privileged-intent mismatch when the code requests an intent that is not enabled in the Developer Portal.
