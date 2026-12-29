import Link from "next/link";
import { LockKeyholeIcon, LogInIcon, LogOutIcon, ShieldCheckIcon } from "lucide-react";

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
    <div className={styles.card}>
      {account ? (
        <Link href="/admin/user-settings" className={styles.identity} aria-label="Open user settings"
          aria-current={returnTo === "/admin/user-settings" ? "page" : undefined}>
          <span className={styles.avatar} aria-hidden="true">{account.initials}</span>
          <span className={styles.copy}>
            <strong dir="auto">{account.name}</strong>
            <small>{isFetching ? "Checking session" : account.role + (account.developer ? " · Developer" : " · Discord")}</small>
          </span>
        </Link>
      ) : <span>Session required</span>}
      <a
        className={styles.action}
        href={isConnected ? logoutHref : href}
        aria-label={sessionAction(account?.developer)}
        title={sessionAction(account?.developer)}
        data-testid={isConnected ? "discord-session-logout-card" : "discord-session-login-card"}
      >
        {isConnected ? <LogOutIcon aria-hidden="true" /> : <LogInIcon aria-hidden="true" />}
      </a>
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
