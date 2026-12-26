// This helper is used only by the server login page and route.
// Rust independently enforces the same guild and environment boundary.
export function developerLoginEnabledForGuild(guildId: string): boolean {
  const env = process.env;
  const configuredGuild = env.DISCORD_DEV_GUILD_ID?.trim();
  return Boolean(
    ["development", "test"].includes(env.TJARVIS_ENV?.trim() ?? "") &&
      ["true", "1", "yes", "on"].includes(
        env.TJARVIS_ADMIN_DEV_LOGIN_ENABLED?.trim().toLowerCase() ?? "",
      ) &&
      env.TJARVIS_ADMIN_MODE?.trim() === "discord_rbac" &&
      configuredGuild &&
      /^[0-9]{5,25}$/.test(configuredGuild) &&
      guildId === configuredGuild &&
      env.TJARVIS_ADMIN_DEV_LOGIN_USERNAME?.trim() &&
      env.TJARVIS_ADMIN_DEV_LOGIN_PASSWORD?.trim(),
  );
}
