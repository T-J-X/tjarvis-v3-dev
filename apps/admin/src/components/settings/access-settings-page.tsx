import * as React from "react";
import Link from "next/link";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { ArrowDownIcon, LockKeyholeIcon, RefreshCwIcon, ShieldCheckIcon } from "lucide-react";

import type { AdminSession } from "@/lib/admin-auth";
import type { AdminOverview } from "@/lib/admin-types";
import { cn } from "@/lib/utils";
import {
  type AdminApiResult,
  type AdminRbacPolicy,
  type DiscordRoleRecord,
  discordRolesQuery,
  getAdminRbac,
  updateAdminRbac,
} from "@/lib/admin-api";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { Field, FieldContent, FieldDescription, FieldGroup, FieldLabel, FieldLegend, FieldSet } from "@/components/ui/field";
import { StatusPill } from "@/components/shared/status";
import { ToastBridge } from "@/components/shared/toast-bridge";
import { sessionIdentity } from "@/components/shell/session-identity";
import { Checkbox } from "@/components/ui/checkbox";
import { Badge } from "@/components/ui/badge";

import glass from "@/components/shell/navigation-glass.module.css";
import panel from "@/components/console/section-panel.module.css";
import styles from "./settings-page.module.css";

export function AccessSettingsPage({
  overview,
  session,
}: {
  overview: AdminOverview;
  session: AdminSession;
}) {
  const queryClient = useQueryClient();
  const account = sessionIdentity(session);
  const [draft, setDraft] = React.useState<AdminRbacPolicy | null>(null);

  const policyQuery = useQuery({
    queryKey: ["admin-rbac-policy", overview.guildId],
    queryFn: () => getAdminRbac(overview.guildId),
    staleTime: 20_000,
    retry: false,
  });
  const rolesQuery = useQuery(discordRolesQuery(overview.guildId));

  const policy = policyQuery.data?.ok ? policyQuery.data.payload : null;
  const roles = React.useMemo(() => {
    const rows = rolesQuery.data?.ok ? rolesQuery.data.payload?.roles ?? [] : [];
    return rows
      .filter((role) => !role.is_deleted && role.role_id !== overview.guildId)
      .sort((left, right) => {
        const byPosition = (right.position ?? 0) - (left.position ?? 0);
        if (byPosition !== 0) {
          return byPosition;
        }
        return roleName(left).localeCompare(roleName(right));
      });
  }, [overview.guildId, rolesQuery.data]);

  const selectedRoleIds = draft?.roleIds ?? policy?.roleIds ?? [];
  const ownerBypass = draft?.ownerBypass ?? policy?.ownerBypass ?? false;
  const wouldLockOut = Boolean(policy && !ownerBypass && !roles.some((role) => selectedRoleIds.includes(role.role_id)));
  const isDirty = policy && (ownerBypass !== policy.ownerBypass || !sameStringSet(selectedRoleIds, policy.roleIds));

  const savePolicy = useMutation({
    mutationFn: () =>
      updateAdminRbac({
        guild_id: overview.guildId,
        role_ids: selectedRoleIds,
        owner_bypass: ownerBypass,
        actor_user_id: session.user_id,
      }),
    onSuccess: async (result) => {
      if (result.ok && result.payload) {
        const { guild_id, value } = result.payload.setting;
        queryClient.setQueryData(["admin-rbac-policy", guild_id], {
          ...result,
          payload: { guildId: guild_id, roleIds: value.role_ids, ownerBypass: value.owner_bypass },
        });
        setDraft(null);
        await Promise.all([
          queryClient.invalidateQueries({ queryKey: ["admin-rbac-policy", overview.guildId] }),
          queryClient.invalidateQueries({ queryKey: ["admin-overview", overview.guildId] }),
        ]);
        ToastBridge.success("RBAC policy saved", { description: "Your access settings are saved on the server." });
      } else {
        ToastBridge.error("RBAC save failed", { description: result.error ?? `The server returned HTTP ${result.status}.` });
      }
    },
  });

  const saveResult = savePolicy.data;
  const readState = policyQuery.data?.ok ? "ready" : policyQuery.data?.status === 401 ? "needs-proof" : "watch";
  const roleState = rolesQuery.data?.ok ? "ready" : rolesQuery.data?.status === 401 ? "needs-proof" : "watch";
  const canWrite = Boolean(session.authenticated && session.guild_id === overview.guildId && policy
    && rolesQuery.data?.ok && !savePolicy.isPending);

  function setRole(roleId: string, selected: boolean) {
    if (!canWrite) return;
    savePolicy.reset();
    const roleIds = selected ? Array.from(new Set([...selectedRoleIds, roleId])) : selectedRoleIds.filter((id) => id !== roleId);
    setDraft({ guildId: overview.guildId, roleIds, ownerBypass });
  }

  function resetPolicy() {
    savePolicy.reset();
    setDraft(null);
  }

  return (
    <div className={cn(panel.surface, styles.access)} data-testid="access-settings-page">
      <section className={panel.split} aria-labelledby="access-policy">
        <div className={panel.paper} data-console-banner>
          <div className={panel.topLine}>
            <span className={panel.capsule}><ShieldCheckIcon aria-hidden="true" />Access policy</span>
            <StatusPill state={account ? "ready" : "needs-proof"}>
              {account ? "Session ready" : "Login needed"}
            </StatusPill>
          </div>
          <div className={panel.headline}>
            <div>
              <h2 id="access-policy" dir="auto">{overview.guildName}</h2>
              <p>
                <bdi>{account?.name ?? "Signed out"}</bdi> · {account?.label ?? "Save controls locked"}
              </p>
            </div>
            <div className={panel.actions}>
              {(!policyQuery.data?.ok || !rolesQuery.data?.ok) && (
                <Button variant="outline" disabled={policyQuery.isFetching || rolesQuery.isFetching}
                  onClick={() => void Promise.all([policyQuery.refetch(), rolesQuery.refetch()])}>
                  Reload policy and roles
                </Button>
              )}
              <Button asChild>
                <a href="#access-controls">Access controls <ArrowDownIcon aria-hidden="true" /></a>
              </Button>
              <Button asChild variant="outline">
                <Link href="/admin/doctor">Open Doctor</Link>
              </Button>
            </div>
          </div>
        </div>
        <div className={glass.seam} aria-hidden="true" />
        <dl className={styles.accessSummary} aria-label="Policy summary">
          <div>
            <dt>RBAC policy</dt>
            <dd>{policyStatusText(policyQuery.data, "Waiting for policy")}</dd>
          </div>
          <div>
            <dt>Owner bypass</dt>
            <dd>{!policy && !draft ? "—" : ownerBypass ? "Allowed" : "Role-only"}</dd>
          </div>
          <div>
            <dt>Selected roles</dt>
            <dd>{!policy && !draft ? "—" : selectedRoleIds.length}</dd>
          </div>
          <div>
            <dt>Data source</dt>
            <dd>{overview.apiMode === "rust" ? "Server" : "Preview"}</dd>
          </div>
        </dl>
      </section>

      <section id="access-controls" tabIndex={-1} className={styles.accessGrid} aria-label="Dashboard access">
        <Card className={styles.card}>
          <CardHeader>
            <CardTitle>Owner bypass</CardTitle>
            <CardDescription>Allow the Discord owner to sign in without a selected role.</CardDescription>
          </CardHeader>
          <CardContent>
            <Field
              className={styles.ownerBypassField}
              data-disabled={!canWrite}
              orientation="horizontal"
            >
              <Checkbox
                id="owner-bypass"
                checked={ownerBypass}
                disabled={!canWrite}
                onCheckedChange={(checked) => {
                  savePolicy.reset();
                  setDraft({ guildId: overview.guildId, roleIds: selectedRoleIds, ownerBypass: checked === true });
                }}
              />
              <FieldContent>
                <FieldLabel htmlFor="owner-bypass">
                  {!policy && !draft ? "Owner bypass unavailable" : ownerBypass ? "Owner bypass enabled" : "Owner bypass disabled"}
                </FieldLabel>
                <FieldDescription>
                  {account?.developer
                    ? "Developer sessions use a separate sign-in."
                    : account && session.is_owner ? "This session matches the owner account." : "Role match controls administrator access."}
                </FieldDescription>
              </FieldContent>
            </Field>
          </CardContent>
          {(policyQuery.isFetching || !policyQuery.data?.ok) && (
            <CardContent>
              <StatusPill state={readState}>{policyQuery.isFetching ? "Loading" : policyLabel(policyQuery.data)}</StatusPill>
            </CardContent>
          )}
        </Card>

        <Card className={styles.card}>
          <CardHeader>
            <CardTitle>Administrator roles</CardTitle>
            <CardDescription>Choose which synced Discord roles can open the dashboard.</CardDescription>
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
              <FieldLegend className="sr-only">Available Discord roles</FieldLegend>
              <FieldGroup className={styles.roleList}>
                {roles.length > 0 ? (
                  roles.map((role) => {
                    const selected = selectedRoleIds.includes(role.role_id);
                    const checkboxId = `rbac-role-${role.role_id}`;
                    return (
                      <Field
                        className={styles.roleField}
                        data-disabled={!canWrite}
                        data-selected={selected}
                        key={role.role_id}
                        orientation="horizontal"
                      >
                        <Checkbox
                          id={checkboxId}
                          checked={selected}
                          disabled={!canWrite}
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
                      <EmptyTitle>{rolesQuery.data?.ok ? "No cached roles" : "Role cache unavailable"}</EmptyTitle>
                      <EmptyDescription>{policyStatusText(rolesQuery.data, "No cached roles are visible yet")}</EmptyDescription>
                    </EmptyHeader>
                  </Empty>
                )}
              </FieldGroup>
            </FieldSet>
          </CardContent>
          {(rolesQuery.isFetching || !rolesQuery.data?.ok) && (
            <CardContent>
              <StatusPill state={roleState}>{rolesQuery.isFetching ? "Loading roles" : policyLabel(rolesQuery.data)}</StatusPill>
            </CardContent>
          )}
        </Card>

        <div className={styles.accessChanges}>
          {wouldLockOut && (
            <Alert className={styles.saveAlert} variant="destructive">
              <AlertTitle>No one would be able to sign in with Discord</AlertTitle>
              <AlertDescription>Allow owner bypass or select at least one synced admin role before saving.</AlertDescription>
            </Alert>
          )}
          <div className={styles.accessFooter}>
            <span role="status">
              {isDirty ? "Unsaved access changes" : "Owner bypass and roles are saved together."}
            </span>
            <Button variant="outline" disabled={!policy || savePolicy.isPending} onClick={resetPolicy}>
              <RefreshCwIcon data-icon="inline-start" />
              Reset
            </Button>
            <Button disabled={!canWrite || !isDirty || wouldLockOut || savePolicy.isPending} onClick={() => savePolicy.mutate()}>
              {savePolicy.isPending ? "Saving..." : "Save RBAC"}
            </Button>
          </div>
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
                    ? "Access policy saved."
                    : saveResult?.error ?? `The server returned HTTP ${saveResult?.status}.`}
              </AlertDescription>
            </Alert>
          )}
        </div>
      </section>
    </div>
  );
}

function policyLabel(result: AdminApiResult<unknown> | undefined) {
  if (!result) {
    return "Waiting";
  }
  if (result.ok) {
    return "Loaded";
  }
  if (result.status === 401 || result.status === 403) {
    return "Session needed";
  }
  return `HTTP ${result.status}`;
}

function policyStatusText(result: AdminApiResult<unknown> | undefined, fallback: string) {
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
