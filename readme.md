# Seneschal

A discord bot for byond servers that use the tgstation13 style of verification. Includes commands for finding discord link data by parts, and for performing verification including discord role assignment.

## Requirements

3 environment variables needed

* DISCORD_TOKEN is the auth token for the bot, from the discord developer portal.

* DATABASE_URL is the connection url, including username and password AND initial database. I worked under the assumption that anyone using this would be using a mysql (or mariadb) database since that is what tgstation supports.

* GUILD_ID is the discord server you intend to use the bot in.

Also require a role in discord called verified (not case sensitive).

## Limitations

Only intended to support one game server and one guild pair.
In future, may extend the bot to support multiple of both, but would require quite a lot of rework and would complicate commands... suffice to say, 1:1 is the intention. You could feasibly use multiple bots in one guild, but currently it will only use a role called "verified", so it might be confusing if you try.
