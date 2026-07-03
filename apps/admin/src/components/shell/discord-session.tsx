import Link from "next/link";
import { LockKeyholeIcon, ShieldCheckIcon } from "lucide-react";

import { Button } from "@/components/ui/button";
import { adminLoginPageHref, discordLogoutHref, type AdminSession } from "@/lib/admin-auth";
import type { AdminOverview } from "@/lib/admin-types";
import { cn } from "@/lib/utils";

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
  const guildId = session.guild_id ?? overview.guildId;
  const href = adminLoginPageHref(guildId, returnTo);
  const logoutHref = discordLogoutHref(guildId, returnTo);
  const isConnected = session.authenticated;

  return (
    <div className={cn("discord-session-card", isConnected && "is-connected")}>
      <span className="discord-session-icon">
        {isConnected ? <ShieldCheckIcon /> : <LockKeyholeIcon />}
      </span>
      <div>
        <strong>{isConnected ? "Discord connected" : "Discord login"}</strong>
        <small>{isFetching ? "Checking session" : session.username ?? "Session required"}</small>
      </div>
      <Button asChild size="sm" variant={isConnected ? "outline" : "default"}>
        <Link
          href={isConnected ? logoutHref : href}
          aria-label={isConnected ? "Log out of Discord admin session" : "Sign in to Discord admin session"}
          data-testid={isConnected ? "discord-session-logout-card" : "discord-session-login-card"}
        >
          {isConnected ? "Log out" : "Sign in"}
        </Link>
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
  const isConnected = session.authenticated;
  const guildId = session.guild_id ?? overview.guildId;
  const href = isConnected ? discordLogoutHref(guildId, returnTo) : adminLoginPageHref(guildId, returnTo);
  const label = isFetching ? "Checking Discord" : isConnected ? "Discord connected" : "Sign in";

  return (
    <Button asChild size={compact ? "sm" : "default"} variant={isConnected ? "outline" : "default"} className="discord-session-button">
      <Link
        href={href}
        aria-label={isConnected ? "Log out of Discord admin session" : "Sign in to Discord admin session"}
        data-testid={isConnected ? "discord-session-logout-button" : "discord-session-login-button"}
      >
        {isConnected ? <ShieldCheckIcon data-icon="inline-start" /> : <LockKeyholeIcon data-icon="inline-start" />}
        {compact ? <span className="discord-session-button-label">{isConnected ? "Connected" : "Sign in"}</span> : label}
      </Link>
    </Button>
  );
}
