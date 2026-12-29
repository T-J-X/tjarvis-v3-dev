"use client";

import { useMemo, useState } from "react";
import {
  AlertTriangleIcon,
  CheckCircle2Icon,
  EyeIcon,
  PlusIcon,
  PowerIcon,
  PowerOffIcon,
  RadioTowerIcon,
  SaveIcon,
  SendIcon,
  UserRoundCogIcon,
} from "lucide-react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { ToastBridge } from "@/components/shared/toast-bridge";
import { useApiHealth, usePublishingStatus } from "@/components/shared/api-health-provider";

import {
  type AdminApiResult as ApiResult,
  fetchAdminApi,
  discordChannelsQuery,
  type DiscordRoleRecord,
  discordRolesQuery,
  type DiscordChannelRecord,
  isMessageChannel,
} from "@/lib/admin-api";
import type { AdminSession } from "@/lib/admin-auth";
import type { AdminOverview } from "@/lib/admin-types";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { Field, FieldDescription, FieldGroup, FieldLabel, FieldLegend, FieldSet } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import {
  Select,
  SelectContent,
  SelectGroup,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { Textarea } from "@/components/ui/textarea";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { cn } from "@/lib/utils";
import { StatusIcon, StatusPill, loadedCount, recordStatusLabel, type ReadinessState } from "@/components/shared/status";
import { StudioLifecyclePreview, StudioWorkflowStrip } from "@/components/studio/studio-workflow";

import { moduleReceiptsQuery, receiptState, selectedChannel, selectedRole } from "./workbench-data";
import { hasId, postingIntent, validPostingMode } from "./posting-intent";
import actionTable from "./posting-actions.module.css";
import styles from "./studio-workbench.module.css";

type RolePanelRecord = {
  id: string;
  guild_id: string;
  channel_id?: string | null;
  message_id?: string | null;
  title: string;
  enabled: boolean;
  created_at: string;
  updated_at: string;
};

type RolePanelOptionRecord = {
  id: string;
  role_panel_id: string;
  role_id: string;
  label: string;
  description?: string | null;
  emoji?: string | null;
  created_at: string;
  updated_at: string;
};

type RolePanelView = {
  panel: RolePanelRecord;
  options: RolePanelOptionRecord[];
};

type ReactionRoleRecord = {
  id: string;
  guild_id: string;
  channel_id: string;
  message_id: string;
  role_id: string;
  emoji: string;
  enabled: boolean;
  created_at: string;
  updated_at: string;
};

type ReactionRoleAssignmentRecord = {
  id: string;
  reaction_role_id?: string | null;
  guild_id: string;
  channel_id: string;
  message_id: string;
  user_id: string;
  role_id: string;
  emoji: string;
  action: string;
  status: string;
  dry_run: boolean;
  job_id?: string | null;
  error?: string | null;
  created_at: string;
};

type RolePanelsPayload = {
  panels?: RolePanelView[];
};

type ReactionRolesPayload = {
  reaction_roles?: ReactionRoleRecord[];
};

type ReactionAssignmentsPayload = {
  assignments?: ReactionRoleAssignmentRecord[];
};

type RolePanelPreviewPayload = {
  panel_id?: string;
  preview?: {
    title?: string;
    content?: string;
  };
};

type RolePanelPublishPayload = {
  panel?: RolePanelRecord;
  preview?: {
    title?: string;
    content?: string;
  };
  delivery_id?: string;
  delivery_job_id?: string | null;
  dry_run?: boolean;
  operation?: string;
  webhook_id?: string | null;
};

type ActionNotice = {
  state: ReadinessState;
  title: string;
  detail: string;
};

export function RolesWorkbench({
  overview,
  session,
}: {
  overview: AdminOverview;
  session: AdminSession;
}) {
  const queryClient = useQueryClient();
  const data = useRolesData(overview.guildId);
  const publishing = usePublishingStatus();
  const { canWrite, live } = postingIntent(overview, session, publishing.state, useApiHealth().mode?.guildId);
  const [selectedPanelId, setSelectedPanelId] = useState("");
  const [panelTitle, setPanelTitle] = useState("Choose your roles");
  const [panelEnabled, setPanelEnabled] = useState(false);
  const [panelChannelId, setPanelChannelId] = useState("");
  const [optionRoleId, setOptionRoleId] = useState("");
  const [optionLabel, setOptionLabel] = useState("Member");
  const [optionDescription, setOptionDescription] = useState("Self-assignable role");
  const [optionEmoji, setOptionEmoji] = useState("*");
  const [reactionChannelId, setReactionChannelId] = useState("");
  const [reactionMessageId, setReactionMessageId] = useState("");
  const [reactionRoleId, setReactionRoleId] = useState("");
  const [reactionEmoji, setReactionEmoji] = useState("*");
  const [serverPreview, setServerPreview] = useState("");
  const [notice, setNotice] = useState<ActionNotice | null>(null);

  const activePanel = selectedPanelId
    ? data.panels.find((view) => view.panel.id === selectedPanelId) ?? null
    : null;
  const preferredChannelId = preferredRoleChannelId(data.channelOptions);
  const effectivePanelChannelId = selectedChannel(panelChannelId, data.channelOptions, selectedPanelId ? "" : preferredChannelId);
  const panelUnavailable = !!selectedPanelId && !activePanel;
  const channelUnavailable = !!panelChannelId && !effectivePanelChannelId;
  const effectiveReactionChannelId = selectedChannel(reactionChannelId, data.channelOptions, preferredChannelId);
  const effectiveOptionRoleId = selectedRole(optionRoleId, data.roleOptions, data.roleOptions[0]?.role_id ?? "");
  const effectiveReactionRoleId = selectedRole(reactionRoleId, data.roleOptions, effectiveOptionRoleId);
  function canPublishPanel(view: RolePanelView) {
    const savedChannel = selectedChannel(view.panel.channel_id ?? "", data.channelOptions);
    return view.panel.guild_id === overview.guildId && !!savedChannel && view.options.length > 0
      && (view.panel.id !== selectedPanelId || savedChannel === effectivePanelChannelId);
  }

  function livePanel(view: RolePanelView) {
    return live && canPublishPanel(view) && view.panel.enabled
      && (view.panel.id !== selectedPanelId || panelEnabled)
      && view.options.every((option) => selectedRole(option.role_id, data.roleOptions));
  }

  const draftOptions = activePanel?.options.length
    ? activePanel.options
    : [
        {
          id: "draft",
          role_panel_id: "draft",
          role_id: effectiveOptionRoleId || "1234567890",
          label: optionLabel || "Member",
          description: optionDescription || null,
          emoji: optionEmoji || null,
          created_at: "",
          updated_at: "",
        },
      ];
  const previewContent = serverPreview || buildLocalPanelPreview(panelTitle, draftOptions);

  function actorPayload() {
    return session.user_id ? { actor_user_id: session.user_id } : {};
  }

  async function refreshRoles() {
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: ["roles-workbench"] }),
      queryClient.invalidateQueries({ queryKey: ["admin-overview", overview.guildId] }),
    ]);
  }

  function report<T>(title: string, result: ApiResult<T>, successDetail: (payload: T | null) => string) {
    const detail = result.ok ? successDetail(result.payload) : result.error ?? `Rust returned HTTP ${result.status}.`;
    setNotice({
      state: result.ok ? "ready" : result.status === 401 || result.status === 403 ? "needs-proof" : "blocked",
      title: result.ok ? title : `${title} failed`,
      detail,
    });
    if (result.ok) {
      ToastBridge.success(title, { description: detail });
    } else {
      ToastBridge.error(title, { description: result.error ?? `Action failed (HTTP ${result.status})` });
    }
  }

  function selectPanel(view: RolePanelView) {
    setSelectedPanelId(view.panel.id);
    setPanelTitle(view.panel.title);
    setPanelEnabled(view.panel.enabled);
    setPanelChannelId(view.panel.channel_id ?? "");
    const firstOption = view.options[0];
    if (firstOption) {
      setOptionRoleId(firstOption.role_id);
      setOptionLabel(firstOption.label);
      setOptionDescription(firstOption.description ?? "");
      setOptionEmoji(firstOption.emoji ?? "");
    }
    setServerPreview("");
  }

  function newPanelDraft() {
    setSelectedPanelId("");
    setPanelTitle("Choose your roles");
    setPanelEnabled(false);
    setPanelChannelId(preferredChannelId);
    setServerPreview("");
  }

  const savePanel = useMutation({
    mutationFn: () => {
      const body = {
        guild_id: overview.guildId,
        channel_id: effectivePanelChannelId || undefined,
        title: panelTitle.trim(),
        enabled: panelEnabled,
        ...actorPayload(),
      };
      if (activePanel) {
        return fetchAdminApi<RolePanelRecord>(`roles/panels/${encodeURIComponent(activePanel.panel.id)}`, {
          method: "PATCH",
          headers: { "content-type": "application/json" },
          body: JSON.stringify(body),
        });
      }
      return fetchAdminApi<RolePanelRecord>("roles/panels", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify(body),
      });
    },
    onSuccess: async (result) => {
      report(activePanel ? "Role panel saved" : "Role panel created", result, (panel) => {
        if (panel?.id) {
          setSelectedPanelId(panel.id);
          setPanelTitle(panel.title);
          setPanelEnabled(panel.enabled);
          setPanelChannelId(panel.channel_id ?? "");
        }
        return panel ? `${panel.title} targets ${panel.channel_id ? shortChannel(panel.channel_id) : "no channel yet"}.` : "Rust saved the role panel.";
      });
      if (result.ok) {
        await refreshRoles();
      }
    },
  });

  const togglePanel = useMutation({
    mutationFn: ({ panel, enabled }: { panel: RolePanelRecord; enabled: boolean }) =>
      fetchAdminApi<RolePanelRecord>(`roles/panels/${encodeURIComponent(panel.id)}`, {
        method: "PATCH",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          enabled,
          ...actorPayload(),
        }),
      }),
    onSuccess: async (result) => {
      report("Panel status updated", result, (panel) => {
        if (panel?.id && panel.id === selectedPanelId) {
          setPanelEnabled(panel.enabled);
        }
        return panel ? `${panel.title} is ${panel.enabled ? "enabled" : "paused"}.` : "Rust updated the role panel.";
      });
      if (result.ok) {
        await refreshRoles();
      }
    },
  });

  const addOption = useMutation({
    mutationFn: (panelId: string) =>
      fetchAdminApi<RolePanelOptionRecord>(`roles/panels/${encodeURIComponent(panelId)}/options`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          role_id: effectiveOptionRoleId,
          label: optionLabel.trim(),
          description: optionDescription.trim() || undefined,
          emoji: optionEmoji.trim() || undefined,
        }),
      }),
    onSuccess: async (result) => {
      report("Panel option added", result, (option) =>
        option ? `${option.label} points to ${roleLabelById(data.roles, option.role_id)}.` : "Rust added the role option."
      );
      if (result.ok) {
        setServerPreview("");
        await refreshRoles();
      }
    },
  });

  const previewPanel = useMutation({
    mutationFn: (panelId: string) =>
      fetchAdminApi<RolePanelPreviewPayload>(`roles/panels/${encodeURIComponent(panelId)}/preview`, {
        method: "GET",
      }),
    onSuccess: (result) => {
      report("Panel preview rendered", result, (payload) => {
        if (payload?.preview?.content) {
          setServerPreview(payload.preview.content);
        }
        return payload?.preview?.title ? `Rust rendered ${payload.preview.title}.` : "Rust rendered the role panel preview.";
      });
    },
  });

  const publishPanel = useMutation({
    mutationFn: ({ panel, dryRun }: { panel: RolePanelRecord; dryRun: boolean }) =>
      fetchAdminApi<RolePanelPublishPayload>(`roles/panels/${encodeURIComponent(panel.id)}/publish`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ ...actorPayload(), dry_run: dryRun }),
      }, (receipt) => validPostingMode(dryRun, receipt)
        && receipt.panel?.id === panel.id && receipt.panel.guild_id === panel.guild_id
        && receipt.panel.channel_id === panel.channel_id
        && hasId(receipt.delivery_id) && hasId(receipt.delivery_job_id)
        && (receipt.dry_run ? receipt.webhook_id == null : receipt.panel.enabled && hasId(receipt.webhook_id))),
    onSuccess: async (result) => {
      report("Panel publish queued", result, (payload) => {
        if (payload?.preview?.content) {
          setServerPreview(payload.preview.content);
        }
        const mode = payload?.dry_run ? "test mode" : "live";
        return payload?.delivery_id ? `${mode} ${payload.operation ?? "publish"} queued as ${payload.delivery_id}.` : `Rust queued a ${mode} publish.`;
      });
      if (result.ok) {
        await refreshRoles();
      }
    },
  });

  const createReactionRole = useMutation({
    mutationFn: () =>
      fetchAdminApi<ReactionRoleRecord>("roles/reaction-roles", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          guild_id: overview.guildId,
          channel_id: effectiveReactionChannelId,
          message_id: reactionMessageId.trim(),
          role_id: effectiveReactionRoleId,
          emoji: reactionEmoji.trim(),
          ...actorPayload(),
        }),
      }),
    onSuccess: async (result) => {
      report("Reaction role created", result, (role) =>
        role ? `${role.emoji} on ${shortChannel(role.channel_id)} now maps to ${roleLabelById(data.roles, role.role_id)}.` : "Rust created the reaction binding."
      );
      if (result.ok) {
        await refreshRoles();
      }
    },
  });

  const toggleReactionRole = useMutation({
    mutationFn: ({ role, enabled }: { role: ReactionRoleRecord; enabled: boolean }) =>
      fetchAdminApi<ReactionRoleRecord>(`roles/reaction-roles/${encodeURIComponent(role.id)}`, {
        method: "PATCH",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          enabled,
          ...actorPayload(),
        }),
      }),
    onSuccess: async (result) => {
      report("Reaction binding updated", result, (role) =>
        role ? `${role.emoji} binding is ${role.enabled ? "enabled" : "paused"}.` : "Rust updated the reaction binding."
      );
      if (result.ok) {
        await refreshRoles();
      }
    },
  });

  const busy =
    data.isFetching ||
    savePanel.isPending ||
    togglePanel.isPending ||
    addOption.isPending ||
    previewPanel.isPending ||
    publishPanel.isPending ||
    createReactionRole.isPending ||
    toggleReactionRole.isPending;

  return (
    <div className={cn(styles.workbench, styles.rolesWorkbench)} data-testid="roles-workbench">
      <section className={cn(styles.livePanel, actionTable.region)}>
        <div className={styles.panelHead}>
          <div>
            <p className="context-label">Roles Studio</p>
            <h3>Role panels and reaction bindings</h3>
          </div>
          <StatusPill state={data.panelsState}>{data.panelsLabel}</StatusPill>
        </div>

        <div className={styles.statGrid}>
          <RoleStat label="Panels" value={String(data.panels.length)} state={data.panelsState} />
          <RoleStat label="Panel options" value={String(data.optionCount)} state={data.optionCount > 0 ? "ready" : "watch"} />
          <RoleStat label="Reactions" value={String(data.reactionRoles.length)} state={data.reactionsState} />
        </div>

        <StudioWorkflowStrip
          label="Roles workflow"
          steps={[
            { label: "Configure", detail: "Panel and channel", state: panelTitle.trim() ? "ready" : "watch" },
            { label: "Preview", detail: "Role rows", state: draftOptions.length > 0 ? "ready" : "watch" },
            { label: activePanel && livePanel(activePanel) ? "Publish live" : "Test panel", detail: publishing.state === "test-mode" ? "No Discord post" : publishing.label, state: publishing.state },
            { label: "Proof", detail: "Binding receipt", state: data.reactionRoles.length > 0 ? "ready" : "watch" },
            { label: "Set live", detail: "Explicit enable", state: panelEnabled ? "ready" : "needs-proof" },
          ]}
        />

        <FieldSet className={styles.sourceForm}>
          <FieldLegend>{activePanel ? "Edit role panel" : "Create role panel"}</FieldLegend>
          <FieldGroup className={styles.formGrid}>
            <Field>
              <FieldLabel htmlFor="roles-panel-title">Panel title</FieldLabel>
              <Input
                id="roles-panel-title"
                value={panelTitle}
                maxLength={100}
                onChange={(event) => {
                  setPanelTitle(event.target.value);
                  setServerPreview("");
                }}
              />
            </Field>
            <Field>
              <FieldLabel>Publish channel</FieldLabel>
              <ChannelSelect channels={data.channelOptions} value={effectivePanelChannelId} onValueChange={setPanelChannelId} />
              {panelUnavailable ? (
                <FieldDescription>The saved panel is unavailable. Reload the panel list before editing.</FieldDescription>
              ) : channelUnavailable ? (
                <FieldDescription>The selected channel is unavailable. Sync channels or choose another before saving.</FieldDescription>
              ) : activePanel && effectivePanelChannelId && activePanel.panel.channel_id !== effectivePanelChannelId ? (
                <FieldDescription>Save the new channel before publishing.</FieldDescription>
              ) : null}
            </Field>
            <Field>
              <FieldLabel>Status</FieldLabel>
              <ToggleGroup
                type="single"
                variant="outline"
                value={panelEnabled ? "enabled" : "paused"}
                onValueChange={(value) => {
                  if (value === "enabled" || value === "paused") {
                    setPanelEnabled(value === "enabled");
                  }
                }}
              >
                <ToggleGroupItem value="paused">Paused</ToggleGroupItem>
                <ToggleGroupItem value="enabled">Enabled</ToggleGroupItem>
              </ToggleGroup>
            </Field>
          </FieldGroup>
          <div className={styles.buttonRow}>
            <Button type="button" disabled={!canWrite || busy || panelUnavailable || channelUnavailable || !panelTitle.trim()} onClick={() => savePanel.mutate()}>
              {activePanel ? <SaveIcon data-icon="inline-start" /> : <PlusIcon data-icon="inline-start" />}
              {activePanel ? "Save panel" : "Create panel"}
            </Button>
            <Button type="button" variant="outline" onClick={newPanelDraft}>
              New panel
            </Button>
            <Button
              type="button"
              variant="outline"
              disabled={!canWrite || busy || !activePanel || activePanel.options.length === 0}
              onClick={() => activePanel && previewPanel.mutate(activePanel.panel.id)}
            >
              <EyeIcon data-icon="inline-start" />
              Preview
            </Button>
            <Button
              type="button"
              disabled={!canWrite || busy || !activePanel || !canPublishPanel(activePanel)}
              onClick={() => activePanel && publishPanel.mutate({ panel: activePanel.panel, dryRun: !livePanel(activePanel) })}
            >
              <SendIcon data-icon="inline-start" />
              {activePanel && livePanel(activePanel) ? "Publish panel live" : "Test panel"}
            </Button>
          </div>
        </FieldSet>

        {data.panels.length > 0 ? (
          <Table className={cn(styles.sourceTable, actionTable.table)}>
            <TableHeader>
              <TableRow>
                <TableHead>Panel</TableHead>
                <TableHead>Channel</TableHead>
                <TableHead>Options</TableHead>
                <TableHead>Status</TableHead>
                <TableHead>Actions</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {data.panels.map((view) => (
                <TableRow data-state={view.panel.id === selectedPanelId ? "selected" : undefined} key={view.panel.id}>
                  <TableCell>
                    <button className={styles.textPickButton} type="button" onClick={() => selectPanel(view)}>
                      <strong>{view.panel.title}</strong>
                      <small>{view.panel.message_id ? `Discord message ${shortId(view.panel.message_id)}` : "Select to edit"}</small>
                    </button>
                  </TableCell>
                  <TableCell>{view.panel.channel_id ? channelLabelById(data.channels, view.panel.channel_id) : "No channel"}</TableCell>
                  <TableCell>
                    <span className={actionTable.optionLabel} aria-hidden="true">Options </span>
                    {view.options.length}
                  </TableCell>
                  <TableCell>
                    <StatusPill state={view.panel.enabled ? "ready" : "test-mode"}>{view.panel.enabled ? "Enabled" : "Paused"}</StatusPill>
                  </TableCell>
                  <TableCell>
                    <div className={styles.actionButtons}>
                      <Button type="button" size="sm" variant="outline" disabled={!canWrite || busy} onClick={() => togglePanel.mutate({ panel: view.panel, enabled: !view.panel.enabled })}>
                        {view.panel.enabled ? <PowerOffIcon data-icon="inline-start" /> : <PowerIcon data-icon="inline-start" />}
                        {view.panel.enabled ? "Pause" : "Enable"}
                      </Button>
                      <Button type="button" size="sm" disabled={!canWrite || busy || !canPublishPanel(view)} onClick={() => publishPanel.mutate({ panel: view.panel, dryRun: !livePanel(view) })}>
                        <SendIcon data-icon="inline-start" />
                        {livePanel(view) ? "Publish live" : "Test panel"}
                      </Button>
                    </div>
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        ) : (
          <Empty className={styles.emptyState}>
            <EmptyHeader>
              <EmptyMedia variant="icon">
                <UserRoundCogIcon />
              </EmptyMedia>
              <EmptyTitle>No role panels yet</EmptyTitle>
              <EmptyDescription>Create a panel, add at least one role option, then preview or publish it.</EmptyDescription>
            </EmptyHeader>
          </Empty>
        )}

        {notice ? (
          <Alert className={styles.resultAlert} variant={notice.state === "blocked" ? "destructive" : "default"}>
            {notice.state === "blocked" ? <AlertTriangleIcon /> : <CheckCircle2Icon />}
            <AlertTitle>{notice.title}</AlertTitle>
            <AlertDescription>{notice.detail}</AlertDescription>
          </Alert>
        ) : null}
      </section>

      <section className={styles.eventsDiscordCard}>
        <div className={styles.panelSubhead}>
          <span>
            <p className="context-label">Discord Preview</p>
            <h3>{panelTitle || "Role panel"}</h3>
          </span>
          <StatusPill state={activePanel?.panel.enabled ? "ready" : "test-mode"}>
            {activePanel?.panel.enabled ? "Enabled" : "Paused"}
          </StatusPill>
        </div>
        <DiscordRolePanelPreview title={panelTitle || "Choose your roles"} content={previewContent} />
        <StudioLifecyclePreview
          label="Role lifecycle preview"
          steps={[
            { label: "Panel saved", detail: activePanel ? "Selected" : "Draft", state: activePanel ? "ready" : "watch" },
            { label: "Options attached", detail: `${draftOptions.length} row(s)`, state: draftOptions.length > 0 ? "ready" : "watch" },
            { label: "Preview rendered", detail: serverPreview ? "Server preview" : "Owner preview", state: previewContent ? "ready" : "watch" },
            { label: "Reaction bound", detail: `${data.reactionRoles.length} binding(s)`, state: data.reactionRoles.length > 0 ? "ready" : "watch" },
            { label: "Publishing", detail: activePanel && livePanel(activePanel) ? "Live Discord" : "Preview only", state: activePanel && livePanel(activePanel) ? "live" : "test-mode" },
          ]}
        />

        <FieldSet className={styles.sourceForm}>
          <FieldLegend>Add panel option</FieldLegend>
          <FieldDescription>Options are stored against the selected panel and become Discord role rows in the preview.</FieldDescription>
          <FieldGroup className={styles.formGrid}>
            <Field>
              <FieldLabel>Role</FieldLabel>
              <RoleSelect roles={data.roleOptions} value={effectiveOptionRoleId} onValueChange={setOptionRoleId} />
              {optionRoleId && !effectiveOptionRoleId && (
                <FieldDescription>The selected role is unavailable. Sync roles or choose another.</FieldDescription>
              )}
            </Field>
            <Field>
              <FieldLabel htmlFor="roles-option-label">Label</FieldLabel>
              <Input id="roles-option-label" value={optionLabel} onChange={(event) => setOptionLabel(event.target.value)} />
            </Field>
            <Field>
              <FieldLabel htmlFor="roles-option-emoji">Emoji</FieldLabel>
              <Input id="roles-option-emoji" value={optionEmoji} onChange={(event) => setOptionEmoji(event.target.value)} />
            </Field>
            <Field className={styles.fullSpan}>
              <FieldLabel htmlFor="roles-option-description">Description</FieldLabel>
              <Textarea
                id="roles-option-description"
                value={optionDescription}
                onChange={(event) => setOptionDescription(event.target.value)}
              />
            </Field>
          </FieldGroup>
          <div className={styles.buttonRow}>
            <Button
              type="button"
              disabled={!canWrite || busy || !activePanel || !effectiveOptionRoleId || !optionLabel.trim()}
              onClick={() => activePanel && addOption.mutate(activePanel.panel.id)}
            >
              <PlusIcon data-icon="inline-start" />
              Add option
            </Button>
          </div>
        </FieldSet>

        <FieldSet className={styles.sourceForm}>
          <FieldLegend>Reaction role binding</FieldLegend>
          <FieldGroup className={styles.formGrid}>
            <Field>
              <FieldLabel>Message channel</FieldLabel>
              <ChannelSelect channels={data.channelOptions} value={effectiveReactionChannelId} onValueChange={setReactionChannelId} />
              {reactionChannelId && !effectiveReactionChannelId && (
                <FieldDescription>The selected channel is unavailable. Sync channels or choose another.</FieldDescription>
              )}
            </Field>
            <Field>
              <FieldLabel>Role</FieldLabel>
              <RoleSelect roles={data.roleOptions} value={effectiveReactionRoleId} onValueChange={setReactionRoleId} />
              {reactionRoleId && !effectiveReactionRoleId && (
                <FieldDescription>The selected role is unavailable. Sync roles or choose another.</FieldDescription>
              )}
            </Field>
            <Field>
              <FieldLabel htmlFor="roles-reaction-message">Message id</FieldLabel>
              <Input id="roles-reaction-message" value={reactionMessageId} onChange={(event) => setReactionMessageId(event.target.value)} />
            </Field>
            <Field>
              <FieldLabel htmlFor="roles-reaction-emoji">Emoji</FieldLabel>
              <Input id="roles-reaction-emoji" value={reactionEmoji} onChange={(event) => setReactionEmoji(event.target.value)} />
            </Field>
          </FieldGroup>
          <div className={styles.buttonRow}>
            <Button
              type="button"
              disabled={!canWrite || busy || !effectiveReactionChannelId || !effectiveReactionRoleId || !reactionMessageId.trim() || !reactionEmoji.trim()}
              onClick={() => createReactionRole.mutate()}
            >
              <PlusIcon data-icon="inline-start" />
              Create binding
            </Button>
          </div>
        </FieldSet>

        {data.reactionRoles.length > 0 ? (
          <Table className={styles.sourceTable}>
            <TableHeader>
              <TableRow>
                <TableHead>Emoji</TableHead>
                <TableHead>Role</TableHead>
                <TableHead>Message</TableHead>
                <TableHead>Status</TableHead>
                <TableHead>Actions</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {data.reactionRoles.map((role) => (
                <TableRow key={role.id}>
                  <TableCell>{role.emoji}</TableCell>
                  <TableCell>{roleLabelById(data.roles, role.role_id)}</TableCell>
                  <TableCell>
                    <button className={styles.textPickButton} type="button" onClick={() => {
                      setReactionChannelId(role.channel_id);
                      setReactionMessageId(role.message_id);
                      setReactionRoleId(role.role_id);
                      setReactionEmoji(role.emoji);
                    }}>
                      <strong>{channelLabelById(data.channels, role.channel_id)}</strong>
                      <small>Message {shortId(role.message_id)}</small>
                    </button>
                  </TableCell>
                  <TableCell>
                    <StatusPill state={role.enabled ? "ready" : "test-mode"}>{role.enabled ? "Enabled" : "Paused"}</StatusPill>
                  </TableCell>
                  <TableCell>
                    <Button type="button" size="sm" variant="outline" disabled={!canWrite || busy} onClick={() => toggleReactionRole.mutate({ role, enabled: !role.enabled })}>
                      {role.enabled ? <PowerOffIcon data-icon="inline-start" /> : <PowerIcon data-icon="inline-start" />}
                      {role.enabled ? "Pause" : "Enable"}
                    </Button>
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        ) : (
          <Empty className={styles.emptyState}>
            <EmptyHeader>
              <EmptyMedia variant="icon">
                <RadioTowerIcon />
              </EmptyMedia>
              <EmptyTitle>No reaction bindings yet</EmptyTitle>
              <EmptyDescription>Bind an emoji on a Discord message to a cached role.</EmptyDescription>
            </EmptyHeader>
          </Empty>
        )}
      </section>
    </div>
  );
}

export function RolesPreview({
  overview,
  session,
}: {
  overview: AdminOverview;
  session: AdminSession;
}) {
  const data = useRolesData(overview.guildId);
  const firstPanel = data.panels[0] ?? null;
  const preview = firstPanel
    ? buildLocalPanelPreview(firstPanel.panel.title, firstPanel.options)
    : buildLocalPanelPreview("Choose your roles", []);

  return (
    <div className={cn(styles.previewPanel, styles.rolesPreviewPanel)}>
      <section className={styles.discordPreviewCard}>
        <div className={styles.panelSubhead}>
          <span>
            <p className="context-label">Roles Preview</p>
            <h3>{firstPanel?.panel.title ?? "Role panel draft"}</h3>
          </span>
          <StatusPill state={firstPanel?.panel.enabled ? "ready" : "test-mode"}>
            {firstPanel?.panel.enabled ? "Enabled" : "Paused"}
          </StatusPill>
        </div>
        <DiscordRolePanelPreview title={firstPanel?.panel.title ?? "Choose your roles"} content={preview} />
      </section>

      <section className={styles.livePanel}>
        <div className={styles.panelHead}>
          <div>
            <p className="context-label">Role Registry</p>
            <h3>{data.panels.length} panel(s)</h3>
          </div>
          <StatusPill state={session.authenticated ? data.panelsState : "needs-proof"}>
            {session.authenticated ? data.panelsLabel : "Login needed"}
          </StatusPill>
        </div>
        <div className={styles.itemList}>
          {data.panels.slice(0, 4).map((view) => (
            <article className={styles.itemCard} key={view.panel.id}>
              <div>
                <strong>{view.panel.title}</strong>
                <StatusPill state={view.panel.enabled ? "ready" : "test-mode"}>
                  {view.panel.enabled ? "Enabled" : "Paused"}
                </StatusPill>
              </div>
              <small>{view.options.length} option(s) - {view.panel.channel_id ? channelLabelById(data.channels, view.panel.channel_id) : "No channel"}</small>
            </article>
          ))}
          {data.panels.length === 0 ? (
            <div className={styles.emptyCard}>Create a role panel from the Studio tab.</div>
          ) : null}
        </div>
      </section>
    </div>
  );
}

export function RolesProof({
  overview,
  session,
}: {
  overview: AdminOverview;
  session: AdminSession;
}) {
  const data = useRolesData(overview.guildId);
  const latestAssignment = data.assignments.find((row) => row.guild_id === overview.guildId);
  const latestDelivery = data.receipts?.latest;
  const rows = [
    {
      label: "Admin session",
      detail: session.authenticated ? `${session.username ?? "Discord user"} can manage role panels.` : "Discord login is required.",
      state: session.authenticated ? "ready" : "needs-proof",
    },
    {
      label: "Role panels",
      detail: data.panelsDetail,
      state: data.panelsState,
    },
    {
      label: "Reaction bindings",
      detail: data.reactionsDetail,
      state: data.reactionsState,
    },
    {
      label: "Latest role assignment",
      detail: latestAssignment
        ? `${latestAssignment.action} ${recordStatusLabel(latestAssignment.status)} for ${roleLabelById(data.roles, latestAssignment.role_id)}.`
        : "No reaction role assignment is visible yet.",
      state: receiptState(latestAssignment),
    },
    {
      label: "Latest panel delivery",
      detail: latestDelivery
        ? `${recordStatusLabel(latestDelivery.status)} panel publish ${shortId(latestDelivery.id)}.`
        : data.receipts?.error ?? "Publish a panel to record a delivery receipt.",
      state: data.receipts?.state ?? "watch",
    },
  ] as const;

  return (
    <div className={cn(styles.proofPanel, styles.proofGrid)}>
      {rows.map((row) => (
        <article className={styles.proofCard} key={row.label}>
          <StatusIcon state={row.state} />
          <div>
            <strong>{row.label}</strong>
            <p>{row.detail}</p>
          </div>
          <StatusPill state={row.state}>{proofLabel(row.state)}</StatusPill>
        </article>
      ))}
    </div>
  );
}

function RoleStat({ label, value, state }: { label: string; value: string; state: ReadinessState }) {
  return (
    <span className={styles.statCell}>
      <small>{label}</small>
      <b>{value}</b>
      <StatusPill state={state}>{proofLabel(state)}</StatusPill>
    </span>
  );
}

function DiscordRolePanelPreview({ title, content }: { title: string; content: string }) {
  return (
    <div className={styles.discordLivePreview}>
      <div className={styles.previewChrome}>
        <span>#roles</span>
        <StatusPill state="test-mode">Preview</StatusPill>
      </div>
      <div className={styles.discordMessagePreview}>
        <span className={styles.discordAvatar}>R</span>
        <div>
          <strong>TJARVIS Roles</strong>
          <small>{title}</small>
          <p>{content}</p>
        </div>
      </div>
    </div>
  );
}

function ChannelSelect({
  channels,
  value,
  onValueChange,
}: {
  channels: DiscordChannelRecord[];
  value: string;
  onValueChange: (value: string) => void;
}) {
  return (
    <Select value={value} onValueChange={onValueChange} disabled={channels.length === 0}>
      <SelectTrigger className={styles.selectTrigger}>
        <SelectValue placeholder={channels.length > 0 ? "Select channel" : "No synced channels"} />
      </SelectTrigger>
      <SelectContent>
        <SelectGroup>
          {channels.map((channel) => (
            <SelectItem value={channel.channel_id} key={channel.channel_id}>
              {channelLabel(channel)}
            </SelectItem>
          ))}
        </SelectGroup>
      </SelectContent>
    </Select>
  );
}

function RoleSelect({
  roles,
  value,
  onValueChange,
}: {
  roles: DiscordRoleRecord[];
  value: string;
  onValueChange: (value: string) => void;
}) {
  return (
    <Select value={value} onValueChange={onValueChange} disabled={roles.length === 0}>
      <SelectTrigger className={styles.selectTrigger}>
        <SelectValue placeholder={roles.length > 0 ? "Select role" : "No synced roles"} />
      </SelectTrigger>
      <SelectContent>
        <SelectGroup>
          {roles.map((role) => (
            <SelectItem value={role.role_id} key={role.role_id}>
              {roleLabel(role)}
            </SelectItem>
          ))}
        </SelectGroup>
      </SelectContent>
    </Select>
  );
}

function useRolesData(guildId: string) {
  const guild = encodeURIComponent(guildId);
  const panelsQuery = useRolesQuery<RolePanelsPayload>(`roles/panels?guild_id=${guild}`, (payload) =>
    Array.isArray(payload.panels) && payload.panels.every((view) => view?.panel?.guild_id === guildId
      && hasId(view.panel.id) && typeof view.panel.enabled === "boolean" && Array.isArray(view.options)
      && view.options.every((option) => option?.role_panel_id === view.panel.id && hasId(option.role_id))));
  const reactionRolesQuery = useRolesQuery<ReactionRolesPayload>(`roles/reaction-roles?guild_id=${guild}`);
  const assignmentsQuery = useRolesQuery<ReactionAssignmentsPayload>(`roles/reaction-role-assignments?guild_id=${guild}&limit=10`);
  const channelsQuery = useQuery(discordChannelsQuery(guildId));
  const rolesQuery = useQuery(discordRolesQuery(guildId));
  const deliveriesQuery = useQuery(moduleReceiptsQuery(guildId, "roles"));

  const panels = useMemo(
    () => (panelsQuery.data?.ok ? panelsQuery.data.payload?.panels ?? [] : []),
    [panelsQuery.data]
  );
  const reactionRoles = useMemo(
    () => (reactionRolesQuery.data?.ok ? reactionRolesQuery.data.payload?.reaction_roles ?? [] : []),
    [reactionRolesQuery.data]
  );
  const assignments = useMemo(
    () => (assignmentsQuery.data?.ok ? assignmentsQuery.data.payload?.assignments ?? [] : []),
    [assignmentsQuery.data]
  );
  const channels = useMemo(
    () => (channelsQuery.data?.ok ? channelsQuery.data.payload?.channels ?? [] : []),
    [channelsQuery.data]
  );
  const roles = useMemo(
    () => (rolesQuery.data?.ok ? rolesQuery.data.payload?.roles ?? [] : []),
    [rolesQuery.data]
  );
  const channelOptions = useMemo(
    () =>
      channels
        .filter(isMessageChannel)
        .sort((left, right) => channelLabel(left).localeCompare(channelLabel(right))),
    [channels]
  );
  const roleOptions = useMemo(
    () =>
      roles
        .filter((role) => !role.is_deleted && role.name !== "@everyone" && role.role_id !== guildId)
        .sort((left, right) => (right.position ?? 0) - (left.position ?? 0)),
    [roles, guildId]
  );
  const optionCount = useMemo(() => panels.reduce((count, view) => count + view.options.length, 0), [panels]);

  return {
    panels,
    reactionRoles,
    assignments,
    channels,
    roles,
    receipts: deliveriesQuery.data,
    channelOptions,
    roleOptions,
    optionCount,
    isFetching:
      panelsQuery.isFetching ||
      reactionRolesQuery.isFetching ||
      assignmentsQuery.isFetching ||
      channelsQuery.isFetching ||
      rolesQuery.isFetching ||
      deliveriesQuery.isFetching,
    panelsState: stateFromResult(panelsQuery.data, panelsQuery.isFetching),
    reactionsState: stateFromResult(reactionRolesQuery.data, reactionRolesQuery.isFetching),
    assignmentsState: stateFromResult(assignmentsQuery.data, assignmentsQuery.isFetching),
    panelsLabel: labelFromResult(panelsQuery.data, panelsQuery.isFetching),
    panelsDetail: panelsQuery.data?.ok
      ? loadedCount(panels.length, "role panel")
      : protectedDetail(panelsQuery.data, "Role panels have not loaded."),
    reactionsDetail: reactionRolesQuery.data?.ok
      ? loadedCount(reactionRoles.length, "reaction binding")
      : protectedDetail(reactionRolesQuery.data, "Reaction roles have not loaded."),
  };
}

function useRolesQuery<T>(path: string, validate?: (payload: T) => boolean) {
  return useQuery({
    queryKey: ["roles-workbench", path],
    queryFn: () => fetchAdminApi<T>(path, undefined, validate),
    staleTime: 20_000,
    retry: false,
  });
}

function stateFromResult(result: ApiResult<unknown> | undefined, isFetching: boolean): ReadinessState {
  if (isFetching && !result) {
    return "test-mode";
  }
  if (!result) {
    return "watch";
  }
  if (result.ok) {
    return "ready";
  }
  if (result.status === 401 || result.status === 403) {
    return "needs-proof";
  }
  return "blocked";
}

function labelFromResult(result: ApiResult<unknown> | undefined, isFetching: boolean) {
  if (isFetching && !result) {
    return "Loading";
  }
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

function protectedDetail(result: ApiResult<unknown> | undefined, fallback: string) {
  if (!result) {
    return fallback;
  }
  if (result.status === 401 || result.status === 403) {
    return result.status === 401 ? "Sign in to manage this server." : "This session does not have access to that resource.";
  }
  return result.error ?? `Rust returned HTTP ${result.status}.`;
}

function proofLabel(state: ReadinessState) {
  if (state === "ready") {
    return "Ready";
  }
  if (state === "blocked") {
    return "Blocked";
  }
  if (state === "needs-proof") {
    return "Login";
  }
  if (state === "test-mode") {
    return "Preview";
  }
  return "Watch";
}

function buildLocalPanelPreview(title: string, options: RolePanelOptionRecord[]) {
  const rows = options.length > 0 ? options : [];
  if (rows.length === 0) {
    return `Role Panel: ${title}\nAdd at least one role option before publishing.`;
  }
  return [
    `Role Panel: ${title}`,
    ...rows.map((option) => `${option.emoji || "-"} ${option.label} -> <@&${option.role_id}> ${option.description ?? ""}`.trim()),
  ].join("\n");
}

function preferredRoleChannelId(channels: DiscordChannelRecord[]) {
  return (
    channels.find((channel) => channel.name?.toLowerCase().includes("role"))?.channel_id ??
    channels.find((channel) => channel.name?.toLowerCase().includes("rules"))?.channel_id ??
    channels.find((channel) => channel.name?.toLowerCase().includes("general"))?.channel_id ??
    channels[0]?.channel_id ??
    ""
  );
}

function channelLabel(channel: DiscordChannelRecord) {
  const name = channel.name?.trim() || channel.channel_id;
  return `#${name}${channel.bot_can_manage_webhooks ? "" : " - no webhooks"}`;
}

function channelLabelById(channels: DiscordChannelRecord[], id: string) {
  const channel = channels.find((candidate) => candidate.channel_id === id);
  return channel ? channelLabel(channel) : shortChannel(id);
}

function roleLabel(role: DiscordRoleRecord) {
  return role.name?.trim() || role.role_id;
}

function roleLabelById(roles: DiscordRoleRecord[], id: string) {
  const role = roles.find((candidate) => candidate.role_id === id);
  return role ? roleLabel(role) : shortId(id);
}

function shortChannel(value: string) {
  return value.length > 8 ? `#${value.slice(-6)}` : `#${value}`;
}

function shortId(value: string) {
  return value.length > 12 ? `${value.slice(0, 8)}...${value.slice(-4)}` : value;
}
