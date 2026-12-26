import { LockKeyholeIcon, ShieldCheckIcon } from "lucide-react";

import { Button } from "@/components/ui/button";
import { adminLoginPageHref, discordLogoutHref, type AdminSession } from "@/lib/admin-auth";
import type { AdminOverview } from "@/lib/admin-types";
import { cn } from "@/lib/utils";
import { sessionIdentity } from "./session-identity";
import styles from "./discord-session.module.css";

function sessionAction(developer?: boolean) {
  if (developer === undefined) return "Sign in to Discord admin session";
  return developer ? "Log out of developer session" : "Log out of Discord admin session";
}

export function DiscordSessionCard({
  overview,
  session,
  returnTo,
  isFetching,
}: {
  overview: AdminOverview;
  session: AdminSession;
  returnTo: string;
  isFetching: boolean;
}) {
  const account = sessionIdentity(session);
  const guildId = account ? session.guild_id ?? overview.guildId : overview.guildId;
  const href = adminLoginPageHref(guildId, returnTo);
  const logoutHref = discordLogoutHref(guildId, returnTo);
  const isConnected = Boolean(account);

  return (
    <div className={cn(styles.card, isConnected && styles.connected)}>
      <span className={styles.icon}>
        {isConnected ? <ShieldCheckIcon /> : <LockKeyholeIcon />}
      </span>
      <div className={styles.copy}>
        <strong>{account?.label ?? "Sign in"}</strong>
        <small dir="auto">{isFetching ? "Checking session" : account?.name ?? "Session required"}</small>
      </div>
      <Button asChild size="sm" variant={isConnected ? "outline" : "default"}>
        <a
          href={isConnected ? logoutHref : href}
          aria-label={sessionAction(account?.developer)}
          data-testid={isConnected ? "discord-session-logout-card" : "discord-session-login-card"}
        >
          {isConnected ? "Log out" : "Sign in"}
        </a>
      </Button>
    </div>
  );
}

export function DiscordSessionButton({
  overview,
  session,
  returnTo,
  isFetching,
  compact = false,
}: {
  overview: AdminOverview;
  session: AdminSession;
  returnTo: string;
  isFetching: boolean;
  compact?: boolean;
}) {
  const account = sessionIdentity(session);
  const isConnected = Boolean(account);
  const guildId = account ? session.guild_id ?? overview.guildId : overview.guildId;
  const href = isConnected ? discordLogoutHref(guildId, returnTo) : adminLoginPageHref(guildId, returnTo);
  const label = isFetching ? "Checking session" : isConnected ? "Log out" : "Sign in";

  return (
    <Button
      asChild
      size={compact ? "sm" : "default"}
      variant={isConnected ? "outline" : "default"}
      className={cn(styles.button, compact && styles.compactButton)}
    >
      <a
        href={href}
        aria-label={sessionAction(account?.developer)}
        title={account?.label}
        data-testid={isConnected ? "discord-session-logout-button" : "discord-session-login-button"}
      >
        {isConnected ? <ShieldCheckIcon data-icon="inline-start" /> : <LockKeyholeIcon data-icon="inline-start" />}
        {compact ? <span className={styles.buttonLabel}>{isFetching ? "Checking" : label}</span> : label}
      </a>
    </Button>
  );
}
