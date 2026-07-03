import * as React from "react";
import Link from "next/link";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { LockKeyholeIcon, RefreshCwIcon, ShieldCheckIcon } from "lucide-react";

import type { AdminSession } from "@/lib/admin-auth";
import type { AdminOverview } from "@/lib/admin-types";
import { cn } from "@/lib/utils";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from "@/components/ui/card";
import { Checkbox } from "@/components/ui/checkbox";
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { Field, FieldContent, FieldDescription, FieldGroup, FieldLabel, FieldLegend, FieldSet } from "@/components/ui/field";
import { StatusPill } from "@/components/shared/status";

import styles from "./settings-page.module.css";

type ApiResult<T> = {
  ok: boolean;
  status: number;
  payload: T | null;
  error?: string;
};

type AdminRbacPolicy = {
  guildId: string;
  roleIds: string[];
  ownerBypass: boolean;
};

type DiscordRoleRecord = {
  guild_id: string;
  role_id: string;
  name: string | null;
  position: number | null;
  is_deleted: boolean;
};

type DiscordRolesPayload = {
  roles?: DiscordRoleRecord[];
};

export function AccessSettingsPage({
  overview,
  session,
}: {
  overview: AdminOverview;
  session: AdminSession;
}) {
  const queryClient = useQueryClient();
  const guild = encodeURIComponent(overview.guildId);
  const isPristineForm = React.useRef(true);
  const [selectedRoleIds, setSelectedRoleIds] = React.useState<string[]>([]);
  const [ownerBypass, setOwnerBypass] = React.useState(true);

  const policyQuery = useQuery({
    queryKey: ["admin-rbac-policy", overview.guildId],
    queryFn: () => fetchAdminApi<AdminRbacPolicy>(`admin/rbac?guild_id=${guild}`),
    staleTime: 20_000,
    retry: false,
  });
  const rolesQuery = useQuery({
    queryKey: ["discord-roles", overview.guildId],
    queryFn: () => fetchAdminApi<DiscordRolesPayload>(`discord/guilds/${guild}/roles`),
    staleTime: 60_000,
    retry: false,
  });

  const policy = policyQuery.data?.ok ? policyQuery.data.payload : null;
  const roles = React.useMemo(() => {
    const rows = rolesQuery.data?.ok ? rolesQuery.data.payload?.roles ?? [] : [];
    return rows
      .filter((role) => !role.is_deleted)
      .sort((left, right) => {
        const byPosition = (right.position ?? 0) - (left.position ?? 0);
        if (byPosition !== 0) {
          return byPosition;
        }
        return roleName(left).localeCompare(roleName(right));
      });
  }, [rolesQuery.data]);

  React.useEffect(() => {
    if (!policy || !isPristineForm.current) {
      return;
    }
    setSelectedRoleIds(policy.roleIds);
    setOwnerBypass(policy.ownerBypass);
  }, [policy]);

  const isDirty = policy
    ? ownerBypass !== policy.ownerBypass || !sameStringSet(selectedRoleIds, policy.roleIds)
    : selectedRoleIds.length > 0 || !ownerBypass;

  const savePolicy = useMutation({
    mutationFn: () =>
      fetchAdminApi<{ setting?: unknown }>("admin/rbac", {
        method: "POST",
        headers: {
          "content-type": "application/json",
        },
        body: JSON.stringify({
          guild_id: overview.guildId,
          role_ids: selectedRoleIds,
          owner_bypass: ownerBypass,
          actor_user_id: session.user_id,
        }),
      }),
    onSuccess: async (result) => {
      if (result.ok) {
        isPristineForm.current = true;
        await queryClient.invalidateQueries({ queryKey: ["admin-rbac-policy", overview.guildId] });
        await queryClient.invalidateQueries({ queryKey: ["admin-overview", overview.guildId] });
      }
    },
  });

  const saveResult = savePolicy.data;
  const readState = policyQuery.data?.ok ? "ready" : policyQuery.data?.status === 401 ? "needs-proof" : "watch";
  const roleState = rolesQuery.data?.ok ? "ready" : rolesQuery.data?.status === 401 ? "needs-proof" : "watch";
  const canWrite = session.authenticated && !savePolicy.isPending;

  function setRole(roleId: string, selected: boolean) {
    isPristineForm.current = false;
    setSelectedRoleIds((current) => {
      if (selected) {
        return current.includes(roleId) ? current : [...current, roleId];
      }
      return current.filter((item) => item !== roleId);
    });
  }

  function resetPolicy() {
    isPristineForm.current = true;
    setSelectedRoleIds(policy?.roleIds ?? []);
    setOwnerBypass(policy?.ownerBypass ?? true);
  }

  return (
    <div className={styles.workspace} data-testid="access-settings-page">
      <section className={cn(styles.hero, styles.heroAccess)}>
        <div>
          <h2>Settings and access</h2>
          <p>
            Discord RBAC policy, owner bypass, cached role selection, and the current signed admin session for{" "}
            {overview.guildName}.
          </p>
        </div>
        <div className={styles.profileCard}>
          <span className={styles.securityMark} aria-hidden="true">
            <ShieldCheckIcon />
          </span>
          <span>
            <strong>{session.authenticated ? session.username ?? "Signed in" : "Signed out"}</strong>
            <small>{session.authenticated ? "Discord admin session" : "Save controls locked"}</small>
          </span>
          <StatusPill state={session.authenticated ? "ready" : "needs-proof"}>
            {session.authenticated ? "Session ready" : "Login needed"}
          </StatusPill>
        </div>
      </section>

      <section className={styles.grid}>
        <Card className={styles.card}>
          <CardHeader>
            <CardTitle>Policy summary</CardTitle>
            <CardDescription>Current Rust-backed access policy for the selected guild.</CardDescription>
          </CardHeader>
          <CardContent className={styles.summary}>
            <span className={styles.summaryCell}>
              <b>RBAC read</b>
              <small>{policyStatusText(policyQuery.data, "Waiting for policy")}</small>
            </span>
            <span className={styles.summaryCell}>
              <b>Owner bypass</b>
              <small>{ownerBypass ? "Allowed" : "Role-only"}</small>
            </span>
            <span className={styles.summaryCell}>
              <b>Selected roles</b>
              <small>{selectedRoleIds.length} role(s)</small>
            </span>
            <span className={styles.summaryCell}>
              <b>Data source</b>
              <small>{overview.apiMode === "rust" ? "Rust API" : "Preview"}</small>
            </span>
          </CardContent>
          <CardFooter className={cn("home-card-actions", styles.actions)}>
            <StatusPill state={readState}>{policyQuery.isFetching ? "Loading" : policyLabel(policyQuery.data)}</StatusPill>
            <Button asChild variant="outline">
              <Link href="/admin/doctor">Open Doctor</Link>
            </Button>
          </CardFooter>
        </Card>

        <Card className={styles.card}>
          <CardHeader>
            <CardTitle>Owner bypass</CardTitle>
            <CardDescription>Let the configured Discord owner retain access even before role policy is complete.</CardDescription>
          </CardHeader>
          <CardContent>
            <Field
              className={styles.ownerBypassField}
              data-disabled={!session.authenticated}
              orientation="horizontal"
            >
              <Checkbox
                id="owner-bypass"
                checked={ownerBypass}
                disabled={!session.authenticated}
                onCheckedChange={(checked) => {
                  isPristineForm.current = false;
                  setOwnerBypass(checked === true);
                }}
              />
              <FieldContent>
                <FieldLabel htmlFor="owner-bypass">
                  {ownerBypass ? "Owner bypass enabled" : "Owner bypass disabled"}
                </FieldLabel>
                <FieldDescription>
                  {session.is_owner ? "This session matches the owner account." : "Role match still controls this session."}
                </FieldDescription>
              </FieldContent>
            </Field>
          </CardContent>
        </Card>

        <Card className={cn(styles.card, styles.wideCard)}>
          <CardHeader>
            <CardTitle>Frontend RBAC roles</CardTitle>
            <CardDescription>Select cached Discord roles allowed to use the admin panel.</CardDescription>
          </CardHeader>
          <CardContent>
            <div className={styles.selectedRoleStrip} aria-label="Selected RBAC roles">
              {selectedRoleIds.length > 0 ? (
                selectedRoleIds.map((roleId) => (
                  <Badge variant="outline" className={styles.roleChip} key={roleId}>
                    {roleLabelForId(roles, roleId)}
                  </Badge>
                ))
              ) : (
                <span>No roles selected</span>
              )}
            </div>

            <FieldSet>
              <FieldLegend>Available Discord roles</FieldLegend>
              <FieldGroup className={styles.roleList}>
                {roles.length > 0 ? (
                  roles.map((role) => {
                    const selected = selectedRoleIds.includes(role.role_id);
                    const checkboxId = `rbac-role-${role.role_id}`;
                    return (
                      <Field
                        className={styles.roleField}
                        data-disabled={!session.authenticated}
                        data-selected={selected}
                        key={role.role_id}
                        orientation="horizontal"
                      >
                        <Checkbox
                          id={checkboxId}
                          checked={selected}
                          disabled={!session.authenticated}
                          onCheckedChange={(checked) => setRole(role.role_id, checked === true)}
                        />
                        <FieldContent className={styles.roleFieldContent}>
                          <FieldLabel htmlFor={checkboxId}>{roleName(role)}</FieldLabel>
                          <FieldDescription>{shortRoleId(role.role_id)}</FieldDescription>
                        </FieldContent>
                      </Field>
                    );
                  })
                ) : (
                  <Empty className={styles.emptyState}>
                    <EmptyHeader>
                      <EmptyMedia variant="icon">
                        <LockKeyholeIcon />
                      </EmptyMedia>
                      <EmptyTitle>No cached roles</EmptyTitle>
                      <EmptyDescription>{policyStatusText(rolesQuery.data, "No cached roles are visible yet")}</EmptyDescription>
                    </EmptyHeader>
                  </Empty>
                )}
              </FieldGroup>
            </FieldSet>
          </CardContent>
          <CardFooter className={cn("home-card-actions", styles.actions)}>
            <StatusPill state={roleState}>{rolesQuery.isFetching ? "Loading roles" : policyLabel(rolesQuery.data)}</StatusPill>
            <Button variant="outline" disabled={!policy || savePolicy.isPending} onClick={resetPolicy}>
              <RefreshCwIcon data-icon="inline-start" />
              Reset
            </Button>
            <Button disabled={!canWrite || !isDirty} onClick={() => savePolicy.mutate()}>
              Save RBAC
            </Button>
          </CardFooter>
          {(!session.authenticated || saveResult) && (
            <Alert
              className={styles.saveAlert}
              role={saveResult?.ok === false ? "alert" : "status"}
              variant={saveResult?.ok === false ? "destructive" : "default"}
            >
              <AlertTitle>
                {!session.authenticated ? "Sign in required" : saveResult?.ok ? "RBAC saved" : "Save failed"}
              </AlertTitle>
              <AlertDescription>
                {!session.authenticated
                  ? "Sign in with Discord before changing RBAC policy."
                  : saveResult?.ok
                    ? "RBAC policy saved to Rust."
                    : saveResult?.error ?? `Rust returned HTTP ${saveResult?.status}.`}
              </AlertDescription>
            </Alert>
          )}
        </Card>
      </section>
    </div>
  );
}

async function fetchAdminApi<T>(path: string, init?: RequestInit): Promise<ApiResult<T>> {
  const response = await fetch(`/api/tjarvis/${path}`, {
    cache: "no-store",
    ...init,
  });
  const text = await response.text();
  let payload: T | null = null;

  if (text) {
    try {
      payload = JSON.parse(text) as T;
    } catch {
      payload = null;
    }
  }

  return {
    ok: response.ok,
    status: response.status,
    payload,
    error:
      payload && typeof payload === "object" && "error" in payload
        ? String((payload as { error?: unknown }).error)
        : undefined,
  };
}

function policyLabel(result: ApiResult<unknown> | undefined) {
  if (!result) {
    return "Waiting";
  }
  if (result.ok) {
    return "Rust data";
  }
  if (result.status === 401 || result.status === 403) {
    return "Session needed";
  }
  return `HTTP ${result.status}`;
}

function policyStatusText(result: ApiResult<unknown> | undefined, fallback: string) {
  if (!result) {
    return fallback;
  }
  if (result.ok) {
    return "Loaded";
  }
  return result.error ?? `HTTP ${result.status}`;
}

function roleName(role: DiscordRoleRecord) {
  return role.name?.trim() || shortRoleId(role.role_id);
}

function roleLabelForId(roles: DiscordRoleRecord[], roleId: string) {
  return roles.find((role) => role.role_id === roleId)?.name ?? shortRoleId(roleId);
}

function shortRoleId(roleId: string) {
  return `role ...${roleId.slice(-6)}`;
}

function sameStringSet(left: string[], right: string[]) {
  if (left.length !== right.length) {
    return false;
  }
  const rightSet = new Set(right);
  return left.every((item) => rightSet.has(item));
}
