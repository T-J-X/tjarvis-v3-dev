"use client";

import * as React from "react";
import Link from "next/link";
import { RotateCcwIcon, SaveIcon, RefreshCwIcon } from "lucide-react";
import { useQueryClient } from "@tanstack/react-query";

import { Avatar, AvatarFallback } from "@/components/ui/avatar";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from "@/components/ui/card";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { cn } from "@/lib/utils";
import { ToastBridge } from "@/components/shared/toast-bridge";
import { StatusPill } from "@/components/shared/status";
import { adminLoginPageHref, discordLogoutHref, type AdminSession } from "@/lib/admin-auth";
import type { AdminOverview } from "@/lib/admin-types";
import { DiscordSessionButton } from "@/components/shell/discord-session";

import styles from "./settings-page.module.css";

type PreferenceValues = {
  density: "compact" | "comfortable" | "spacious";
  motion: "reduced" | "subtle" | "crisp";
  landing: "console" | "modules" | "settings";
};

const preferenceDefaults: PreferenceValues = {
  density: "comfortable",
  motion: "subtle",
  landing: "console",
};

const preferenceKeys: Record<keyof PreferenceValues, string> = {
  density: "tjarvis-density",
  motion: "tjarvis-motion",
  landing: "tjarvis-landing",
};

function readPreference<T extends string>(key: string, fallback: T, allowed: readonly T[]): T {
  if (typeof window === "undefined") {
    return fallback;
  }
  const raw = window.localStorage.getItem(key)?.trim();
  if (!raw || !allowed.includes(raw as T)) {
    return fallback;
  }
  return raw as T;
}

function readStoredPreferences(): PreferenceValues {
  return {
    density: readPreference("tjarvis-density", preferenceDefaults.density, ["compact", "comfortable", "spacious"]),
    motion: readPreference("tjarvis-motion", preferenceDefaults.motion, ["reduced", "subtle", "crisp"]),
    landing: readPreference("tjarvis-landing", preferenceDefaults.landing, ["console", "modules", "settings"]),
  };
}

function writePreferences(values: PreferenceValues) {
  window.localStorage.setItem(preferenceKeys.density, values.density);
  window.localStorage.setItem(preferenceKeys.motion, values.motion);
  window.localStorage.setItem(preferenceKeys.landing, values.landing);
}

function formatTime(value: string | null) {
  if (!value) {
    return "Never";
  }
  try {
    return new Intl.DateTimeFormat(undefined, {
      dateStyle: "short",
      timeStyle: "short",
  }).format(new Date(value));
  } catch {
    return value;
  }
}

export function UserSettingsPage({
  overview,
  session,
}: {
  overview: AdminOverview;
  session: AdminSession;
}) {
  const queryClient = useQueryClient();
  const [preferences, setPreferences] = React.useState<PreferenceValues>(readStoredPreferences);
  const [savedPreferences, setSavedPreferences] = React.useState<PreferenceValues>(readStoredPreferences);
  const [lastSavedAt, setLastSavedAt] = React.useState<string | null>(null);
  const [refreshingSession, setRefreshingSession] = React.useState(false);
  const [isSaving, setIsSaving] = React.useState(false);
  const [saveError, setSaveError] = React.useState("");
  const [saveMessage, setSaveMessage] = React.useState("");

  const hasUnsavedChanges = React.useMemo(() => {
    return (
      preferences.density !== savedPreferences.density ||
      preferences.motion !== savedPreferences.motion ||
      preferences.landing !== savedPreferences.landing
    );
  }, [preferences, savedPreferences]);

  const returnTo = "/admin/user-settings";
  const guildId = session.guild_id ?? overview.guildId;
  const loginHref = adminLoginPageHref(guildId, returnTo);
  const logoutHref = discordLogoutHref(guildId, returnTo);

  async function refreshSession() {
    try {
      setRefreshingSession(true);
      await queryClient.invalidateQueries({ queryKey: ["admin-session"] });
      ToastBridge.success("Session check refreshed", { description: "Discord auth session has been reloaded." });
    } catch (error) {
      ToastBridge.error("Session refresh failed", {
        description: error instanceof Error ? error.message : "Could not refresh Discord session.",
      });
    } finally {
      setRefreshingSession(false);
    }
  }

  function setValue<K extends keyof PreferenceValues>(key: K, value: PreferenceValues[K]) {
    setPreferences((current) => ({ ...current, [key]: value }));
  }

  async function savePreferences() {
    if (isSaving) {
      return;
    }
    setIsSaving(true);
    setSaveMessage("");
    setSaveError("");
    try {
      writePreferences(preferences);
      setSavedPreferences(preferences);
      const now = new Date().toISOString();
      setLastSavedAt(now);
      setSaveMessage(`Saved at ${formatTime(now)}`);
      ToastBridge.success("Owner settings saved", {
        description: "These preferences are stored in your browser and are not sent to Rust.",
      });
    } catch (error) {
      const message = error instanceof Error ? error.message : "Failed to persist local settings.";
      setSaveError(message);
      ToastBridge.error("Save failed", { description: message });
    } finally {
      setIsSaving(false);
    }
  }

  function resetPreferences() {
    setPreferences(savedPreferences);
    setSaveMessage("");
    setSaveError("");
  }

  return (
    <div className={styles.workspace}>
      <section className={cn(styles.hero, styles.heroAccess)}>
        <div>
          <h2>Owner settings</h2>
          <p>
            Owner identity, Discord owner session actions, and local console preferences in one place.
          </p>
          <p className={styles.preferencePreview} data-kind="landing" data-value={preferences.landing} aria-hidden="true">
            Local-only preferences are persisted in browser storage and intentionally do not write to Rust.
          </p>
        </div>
        <div className={styles.profileCard}>
          <Avatar size="lg" className={styles.brandAvatar}>
            <AvatarFallback>TJX</AvatarFallback>
          </Avatar>
          <span>
            <strong>{session.username ?? "Owner Session"}</strong>
            <small>{session.authenticated ? "Discord owner connected" : "Session required"}</small>
          </span>
          <StatusPill state={session.authenticated ? "ready" : "needs-proof"}>
            {session.authenticated ? "Signed in" : "Sign in needed"}
          </StatusPill>
        </div>
      </section>

      <section className={styles.grid}>
        <Card className={styles.card}>
          <CardHeader>
            <CardTitle>Console density</CardTitle>
            <CardDescription>Choose how dense the local console should feel.</CardDescription>
          </CardHeader>
          <CardContent>
            <ToggleGroup
              type="single"
              value={preferences.density}
              onValueChange={(value) => value && setValue("density", value as PreferenceValues["density"])}
              variant="outline"
              className={styles.toggle}
              aria-label="Console density"
            >
              <ToggleGroupItem value="compact">Compact</ToggleGroupItem>
              <ToggleGroupItem value="comfortable">Comfortable</ToggleGroupItem>
              <ToggleGroupItem value="spacious">Spacious</ToggleGroupItem>
            </ToggleGroup>
            <PreferencePreview kind="density" value={preferences.density} />
          </CardContent>
        </Card>

        <Card className={styles.card}>
          <CardHeader>
            <CardTitle>Motion</CardTitle>
            <CardDescription>Choose how animated transitions should feel.</CardDescription>
          </CardHeader>
          <CardContent>
            <ToggleGroup
              type="single"
              value={preferences.motion}
              onValueChange={(value) => value && setValue("motion", value as PreferenceValues["motion"])}
              variant="outline"
              className={styles.toggle}
              aria-label="Motion level"
            >
              <ToggleGroupItem value="reduced">Reduced</ToggleGroupItem>
              <ToggleGroupItem value="subtle">Subtle</ToggleGroupItem>
              <ToggleGroupItem value="crisp">Crisp</ToggleGroupItem>
            </ToggleGroup>
            <PreferencePreview kind="motion" value={preferences.motion} />
          </CardContent>
        </Card>

        <Card className={styles.card}>
          <CardHeader>
            <CardTitle>Default landing</CardTitle>
            <CardDescription>Pick the first surface shown after opening admin.</CardDescription>
          </CardHeader>
          <CardContent>
            <ToggleGroup
              type="single"
              value={preferences.landing}
              onValueChange={(value) => value && setValue("landing", value as PreferenceValues["landing"])}
              variant="outline"
              className={styles.toggle}
              aria-label="Default landing"
            >
              <ToggleGroupItem value="console">Console</ToggleGroupItem>
              <ToggleGroupItem value="modules">Modules</ToggleGroupItem>
              <ToggleGroupItem value="settings">Settings</ToggleGroupItem>
            </ToggleGroup>
            <PreferencePreview kind="landing" value={preferences.landing} />
          </CardContent>
        </Card>

        <Card className={cn(styles.card, styles.wideCard)}>
          <CardHeader>
            <CardTitle>Owner session and persistence</CardTitle>
            <CardDescription>Local console preferences plus explicit Discord session refresh and sign-in actions.</CardDescription>
          </CardHeader>
          <CardContent className={styles.summary}>
            <span className={styles.summaryCell}>
              <b>Local storage</b>
              <small>{hasUnsavedChanges ? "Pending changes not saved" : "Saved locally"}</small>
            </span>
            <span className={styles.summaryCell}>
              <b>Last save</b>
              <small>{formatTime(lastSavedAt)}</small>
            </span>
            <span className={styles.summaryCell}>
              <b>Discord session</b>
              <small>{session.authenticated ? "Connected" : "Not connected"}</small>
            </span>
            <span className={styles.summaryCell}>
              <b>Persistence</b>
              <small>Local-only for preferences</small>
            </span>
          </CardContent>
          <CardFooter className={cn("home-card-actions", styles.actions)}>
            <StatusPill state="warning">Local-only preferences</StatusPill>
            <DiscordSessionButton
              overview={overview}
              session={session}
              returnTo={returnTo}
              isFetching={refreshingSession}
              compact={true}
            />
            <Button variant="outline" onClick={refreshSession} disabled={refreshingSession}>
              <RefreshCwIcon data-icon="inline-start" />
              Refresh session
            </Button>
            <Button asChild variant="outline">
              <Link href={session.authenticated ? logoutHref : loginHref}>
                {session.authenticated ? "Sign out" : "Sign in"}
              </Link>
            </Button>
            <Button variant="outline" onClick={resetPreferences} disabled={!hasUnsavedChanges || isSaving}>
              <RotateCcwIcon data-icon="inline-start" />
              Reset
            </Button>
            <Button onClick={savePreferences} disabled={!hasUnsavedChanges || isSaving}>
              <SaveIcon data-icon="inline-start" />
              {isSaving ? "Saving..." : "Save preferences"}
            </Button>
            <Button asChild variant="secondary">
              <Link href="/admin">Return to dashboard</Link>
            </Button>
          </CardFooter>
          {(hasUnsavedChanges || saveMessage || saveError) && (
            <Alert className={styles.saveAlert} role={saveError ? "alert" : "status"} variant={saveError ? "destructive" : "default"}>
              <AlertTitle>{saveError ? "Save failed" : hasUnsavedChanges ? "Unsaved changes" : "Preferences saved"}</AlertTitle>
              <AlertDescription>
                {saveError || saveMessage || "Use Save preferences to persist the current profile."}
              </AlertDescription>
            </Alert>
          )}
        </Card>
      </section>
    </div>
  );
}

function PreferencePreview({ kind, value }: { kind: "density" | "motion" | "landing"; value: string }) {
  const rows =
    kind === "density"
      ? ["Proof checklist", "Discord preview", "Recent receipts"]
      : kind === "motion"
        ? ["Route pulse", "Receipt appears", "Sidebar glow"]
        : ["Overview", "Modules", "Settings"];

  return (
    <div className={styles.preferencePreview} data-kind={kind} data-value={value} aria-hidden="true">
      <span />
      <div>
        {rows.map((row) => (
          <i key={row}>{row}</i>
        ))}
      </div>
    </div>
  );
}
