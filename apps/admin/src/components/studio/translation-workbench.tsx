"use client";

import { useMemo, useState } from "react";
import {
  AlertTriangleIcon,
  EyeIcon,
  LanguagesIcon,
  LockKeyholeIcon,
  PencilIcon,
  PlusIcon,
  PowerIcon,
  PowerOffIcon,
  RadioTowerIcon,
  SendIcon,
  Trash2Icon,
  XIcon,
} from "lucide-react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import type { AdminSession } from "@/lib/admin-auth";
import { ToastBridge } from "@/components/shared/toast-bridge";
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
import { cn } from "@/lib/utils";
import { StatusIcon, StatusPill, type ReadinessState } from "@/components/shared/status";
import {
  GlassPanel,
  LiveDiscordCard,
  MetricTile,
  ProofChecklist,
  TranslationMeshMap,
  type MeshNode,
  type MeshRoute,
  type MeshRouteState,
  type ProofItem,
} from "@/components/dashboard/dashboard-kit";

import styles from "./studio-workbench.module.css";

type ApiResult<T> = {
  ok: boolean;
  status: number;
  payload: T | null;
  error?: string;
};

type ActionNotice = {
  state: ReadinessState;
  title: string;
  detail: string;
};

type DiscordChannelRecord = {
  channel_id: string;
  name: string | null;
  kind: string;
  bot_can_view: boolean;
  bot_can_send_messages: boolean;
  bot_can_manage_webhooks: boolean;
  translation_language_code: string | null;
  translation_enabled: boolean;
  translation_mesh_count: number;
  single_route_count: number;
  last_error: string | null;
};

type DiscordChannelsPayload = {
  channels?: DiscordChannelRecord[];
};

type TranslationRouteRecord = {
  id: string;
  guild_id: string;
  source_channel_id: string;
  target_channel_id: string;
  source_language: string;
  target_language: string;
  enabled: boolean;
  webhook_id: string | null;
};

type TranslationGroupChannel = {
  channel_id: string;
  language: string;
  webhook_id: string | null;
};

type TranslationGroupBundle = {
  group: {
    id: string;
    name: string;
    enabled: boolean;
  };
  channels: TranslationGroupChannel[];
};

type TranslationGroupsPayload = {
  groups?: TranslationGroupBundle[];
};

type TranslationRoutesPayload = {
  routes?: TranslationRouteRecord[];
};

type TranslationRouteTestPayload = {
  delivery_id?: string;
  delivery_ids?: string[];
  dry_run?: boolean;
  plans?: Array<{
    source_channel_id: string;
    target_channel_id: string;
    source_language: string;
    target_language: string;
  }>;
};

type ManualTranslationTestPayload = {
  source_language: string;
  target_language: string;
  input_chars: number;
  output_chars: number;
  translated_text: string;
};

type TranslationDoctorPayload = {
  status?: "ok" | "warning" | "blocked";
  issues?: Array<{
    channel_id: string;
    status: "warning" | "blocked";
    issue: string;
    fix: string;
  }>;
};

type ProviderHealthPayload = {
  provider?: string;
  status?: string;
  latency_ms?: number;
  error?: string | null;
  supported_languages?: Array<{
    code: string;
    name: string;
    targets?: string[];
  }>;
};

type ReceiptPayload = {
  links?: unknown[];
  mirrors?: unknown[];
};

const fallbackLanguages = ["en", "fr", "de"];
const noChannelValue = "__tj_no_channel__";
const noLanguageValue = "__tj_no_language__";

type MeshChannelDraft = {
  key: string;
  channelId: string;
  language: string;
};

export function TranslationMeshWorkbench({
  overview,
  session,
}: {
  overview: AdminOverview;
  session: AdminSession;
}) {
  const queryClient = useQueryClient();
  const mesh = useTranslationMeshData(overview.guildId);
  const canWrite = session.authenticated;
  const languageOptions = mesh.languageOptions;
  const [sourceChannelId, setSourceChannelId] = useState("");
  const [targetChannelId, setTargetChannelId] = useState("");
  const [sourceLanguage, setSourceLanguage] = useState("en");
  const [targetLanguage, setTargetLanguage] = useState("fr");
  const [groupName, setGroupName] = useState("Admin test translation mesh");
  const [groupRows, setGroupRows] = useState<MeshChannelDraft[]>(() => defaultMeshDraftRows());
  const [editingGroupId, setEditingGroupId] = useState<string | null>(null);
  const [activeMeshRouteId, setActiveMeshRouteId] = useState<string | null>(null);
  const [activeMeshPageIndex, setActiveMeshPageIndex] = useState(0);
  const [notice, setNotice] = useState<ActionNotice | null>(null);

  const routeSourceChannelId = safeChannelId(sourceChannelId, mesh.channelOptions, 0);
  const routeTargetChannelId = safeChannelId(targetChannelId, mesh.channelOptions, 1, routeSourceChannelId);
  const safeSourceLanguage = safeLanguage(sourceLanguage, languageOptions, "en");
  const safeTargetLanguage = safeLanguage(targetLanguage, languageOptions, "fr", safeSourceLanguage);
  const resolvedGroupRows = useMemo(
    () => resolveMeshDraftRows(groupRows, mesh.channelOptions, languageOptions),
    [groupRows, languageOptions, mesh.channelOptions]
  );
  const groupChannels = useMemo(() => meshChannelsFromRows(resolvedGroupRows), [resolvedGroupRows]);
  const isEditingGroup = Boolean(editingGroupId);
  const meshMap = useMemo(
    () => buildTranslationMeshMap(mesh.groups, mesh.routes, resolvedGroupRows, mesh.channelOptions),
    [mesh.groups, mesh.routes, mesh.channelOptions, resolvedGroupRows]
  );

  async function refreshTranslation() {
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: ["translation-mesh-workbench"] }),
      queryClient.invalidateQueries({ queryKey: ["studio-endpoint"] }),
      queryClient.invalidateQueries({ queryKey: ["admin-overview"] }),
    ]);
  }

  function actorPayload() {
    return session.user_id ? { actor_user_id: session.user_id } : {};
  }

  function report<T>(title: string, result: ApiResult<T>, successDetail: (payload: T | null) => string) {
    setNotice(noticeFromResult(title, result, successDetail));
    if (result.ok) {
      ToastBridge.success(title, { description: successDetail(result.payload) });
    } else {
      ToastBridge.error(title, { description: result.error ?? "Action failed" });
    }
  }

  function resetGroupEditor() {
    setEditingGroupId(null);
    setGroupName("Admin test translation mesh");
    setGroupRows(defaultMeshDraftRows());
  }

  function editGroup(item: TranslationGroupBundle) {
    setEditingGroupId(item.group.id);
    setGroupName(item.group.name);
    setGroupRows(draftRowsFromGroup(item));
    setNotice(null);
  }

  function updateGroupRow(key: string, patch: Partial<Omit<MeshChannelDraft, "key">>) {
    setGroupRows((rows) => rows.map((row) => (row.key === key ? { ...row, ...patch } : row)));
  }

  function addGroupRow() {
    setGroupRows((rows) => [...rows, createMeshDraftRow("", fallbackLanguages[rows.length] ?? fallbackLanguages[0])]);
  }

  function removeGroupRow(key: string) {
    setGroupRows((rows) => (rows.length > 2 ? rows.filter((row) => row.key !== key) : rows));
  }

  const createRoute = useMutation({
    mutationFn: () =>
      requestTranslationApi<TranslationRouteRecord>("translation/routes", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          guild_id: overview.guildId,
          source_channel_id: routeSourceChannelId,
          target_channel_id: routeTargetChannelId,
          source_language: safeSourceLanguage,
          target_language: safeTargetLanguage,
          ...actorPayload(),
        }),
      }),
    onSuccess: async (result) => {
      report("Translation route created", result, (payload) =>
        payload?.id ? `${routeSummary(payload)} was created in Rust.` : "Rust created the translation route."
      );
      if (result.ok) {
        await refreshTranslation();
      }
    },
  });

  const patchRoute = useMutation({
    mutationFn: ({ id, enabled }: { id: string; enabled: boolean }) =>
      requestTranslationApi<TranslationRouteRecord>(`translation/routes/${encodeURIComponent(id)}`, {
        method: "PATCH",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          enabled,
          ...actorPayload(),
        }),
      }),
    onSuccess: async (result) => {
      report("Translation route updated", result, (payload) =>
        payload?.enabled ? "Route is enabled in Rust." : "Route is paused in Rust."
      );
      if (result.ok) {
        await refreshTranslation();
      }
    },
  });

  const deleteRoute = useMutation({
    mutationFn: (id: string) =>
      requestTranslationApi<TranslationRouteRecord>(`translation/routes/${encodeURIComponent(id)}`, {
        method: "DELETE",
      }),
    onSuccess: async (result) => {
      report("Translation route deleted", result, (payload) =>
        payload?.id ? `Rust deleted route ${payload.id}.` : "Rust deleted the translation route."
      );
      if (result.ok) {
        await refreshTranslation();
      }
    },
  });

  const testRoute = useMutation({
    mutationFn: (id: string) =>
      requestTranslationApi<TranslationRouteTestPayload>(`translation/routes/${encodeURIComponent(id)}/test`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify(actorPayload()),
      }),
    onSuccess: async (result) => {
      const routeId = testRoute.variables;
      if (typeof routeId === "string") {
        setActiveMeshRouteId(routeId);
      }
      report("Route test mode queued", result, (payload) =>
        payload?.delivery_id ? `Test mode delivery ${payload.delivery_id} was recorded.` : "Rust recorded the route test."
      );
      if (result.ok) {
        await refreshTranslation();
      }
    },
  });

  const createGroup = useMutation({
    mutationFn: () =>
      requestTranslationApi<TranslationGroupBundle>("translation/groups", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          guild_id: overview.guildId,
          name: groupName.trim(),
          channels: groupChannels,
          ...actorPayload(),
        }),
      }),
    onSuccess: async (result) => {
      report("Translation mesh created", result, (payload) =>
        payload?.group.id ? `${payload.group.name} was created with ${payload.channels.length} channels.` : "Rust created the mesh group."
      );
      if (result.ok) {
        await refreshTranslation();
      }
    },
  });

  const updateGroup = useMutation({
    mutationFn: () =>
      requestTranslationApi<TranslationGroupBundle>(`translation/groups/${encodeURIComponent(editingGroupId ?? "")}`, {
        method: "PATCH",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          name: groupName.trim(),
          channels: groupChannels,
          ...actorPayload(),
        }),
      }),
    onSuccess: async (result) => {
      report("Translation mesh saved", result, (payload) =>
        payload?.group.id ? `${payload.group.name} now has ${payload.channels.length} channel(s).` : "Rust saved the mesh group."
      );
      if (result.ok) {
        resetGroupEditor();
        await refreshTranslation();
      }
    },
  });

  const patchGroup = useMutation({
    mutationFn: ({ id, enabled }: { id: string; enabled: boolean }) =>
      requestTranslationApi<TranslationGroupBundle["group"]>(`translation/groups/${encodeURIComponent(id)}`, {
        method: "PATCH",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          enabled,
          ...actorPayload(),
        }),
      }),
    onSuccess: async (result) => {
      report("Translation mesh updated", result, (payload) =>
        payload?.enabled ? "Mesh group is enabled in Rust." : "Mesh group is paused in Rust."
      );
      if (result.ok) {
        await refreshTranslation();
      }
    },
  });

  const deleteGroup = useMutation({
    mutationFn: (id: string) =>
      requestTranslationApi<TranslationGroupBundle["group"]>(`translation/groups/${encodeURIComponent(id)}`, {
        method: "DELETE",
      }),
    onSuccess: async (result) => {
      report("Translation mesh deleted", result, (payload) =>
        payload?.id ? `Rust deleted mesh group ${payload.id}.` : "Rust deleted the mesh group."
      );
      if (result.ok) {
        await refreshTranslation();
      }
    },
  });

  const testGroup = useMutation({
    mutationFn: (group: TranslationGroupBundle) =>
      requestTranslationApi<TranslationRouteTestPayload>(`translation/groups/${encodeURIComponent(group.group.id)}/test`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          source_channel_id: group.channels[0]?.channel_id,
          ...actorPayload(),
        }),
      }),
    onSuccess: async (result) => {
      const group = testGroup.variables;
      if (group?.group.id) {
        setActiveMeshRouteId(`group-${group.group.id}-${group.channels[0]?.channel_id}-${group.channels[1]?.channel_id}`);
      }
      report("Mesh test mode queued", result, (payload) => {
        const count = payload?.delivery_ids?.length ?? payload?.plans?.length ?? 0;
        return `${count} test mode fanout delivery record(s) were created.`;
      });
      if (result.ok) {
        await refreshTranslation();
      }
    },
  });

  const busy =
    createRoute.isPending ||
    patchRoute.isPending ||
    deleteRoute.isPending ||
    testRoute.isPending ||
    createGroup.isPending ||
    updateGroup.isPending ||
    patchGroup.isPending ||
    deleteGroup.isPending ||
    testGroup.isPending;
  const canCreateRoute =
    canWrite && !busy && Boolean(routeSourceChannelId && routeTargetChannelId && routeSourceChannelId !== routeTargetChannelId);
  const canCreateGroup =
    canWrite &&
    !busy &&
    Boolean(groupName.trim() && groupChannels.length >= 2 && hasUniqueChannels(groupChannels) && (!isEditingGroup || editingGroupId));

  return (
    <div className={styles.studioFlowLayout} data-testid="translation-workbench">
      <main className={styles.studioFlowMain}>
        <GlassPanel
          title="Translation Mesh"
          description="Build one translation map across Discord channels."
          state={mesh.routesState}
        >
          <div className={styles.statGrid}>
            <MetricTile label="Provider" value={mesh.providerLabel} state={mesh.providerState} />
            <MetricTile label="Mesh mode" value={overview.writeMode === "live" ? "Live" : "Dry-run / Test"} state={overview.writeMode === "live" ? "ready" : "test-mode"} />
            <MetricTile label="Single routes" value={String(mesh.routes.length)} state={mesh.routesState} />
          </div>
        </GlassPanel>

        <div className={styles.translationWorkbench} style={{ display: "grid", gap: "14px" }}>
          <div className={styles.studioFlowMain}>
            <FieldSet className={styles.sourceForm}>
              <FieldLegend>Create translation route</FieldLegend>
              <FieldDescription>
                Creates a one-way Rust translation route. New routes start paused so you can run a test mode check first.
              </FieldDescription>
              <FieldGroup className={styles.formGrid}>
                <Field>
                  <FieldLabel>Source channel</FieldLabel>
                  <ChannelSelect channels={mesh.channelOptions} value={routeSourceChannelId} onValueChange={setSourceChannelId} />
                </Field>
                <Field>
                  <FieldLabel>Target channel</FieldLabel>
                  <ChannelSelect channels={mesh.channelOptions} value={routeTargetChannelId} onValueChange={setTargetChannelId} />
                </Field>
                <Field>
                  <FieldLabel>Source language</FieldLabel>
                  <LanguageSelect languages={languageOptions} value={safeSourceLanguage} onValueChange={setSourceLanguage} />
                </Field>
                <Field>
                  <FieldLabel>Target language</FieldLabel>
                  <LanguageSelect languages={languageOptions} value={safeTargetLanguage} onValueChange={setTargetLanguage} />
                </Field>
              </FieldGroup>
              <div className={styles.buttonRow}>
                <Button type="button" disabled={!canCreateRoute} onClick={() => createRoute.mutate()}>
                  <PlusIcon data-icon="inline-start" />
                  Create route
                </Button>
              </div>
            </FieldSet>

            <FieldSet className={styles.sourceForm}>
              <FieldLegend>{isEditingGroup ? "Edit linked mesh" : "Create linked mesh"}</FieldLegend>
              <FieldDescription>
                Add one row per language channel. TJARVIS mirrors a Discord message from any row to every other row in the mesh.
              </FieldDescription>
              <FieldGroup className={styles.formGrid}>
                <Field className={styles.fullSpan}>
                  <FieldLabel htmlFor="translation-group-name">Mesh name</FieldLabel>
                  <Input id="translation-group-name" value={groupName} onChange={(event) => setGroupName(event.target.value)} />
                </Field>
              </FieldGroup>
              <FieldGroup className={styles.meshChannelEditor}>
                {resolvedGroupRows.map((row, index) => (
                  <div className={styles.meshChannelDraft} key={row.key}>
                    <Field>
                      <FieldLabel>Channel {index + 1}</FieldLabel>
                      <ChannelSelect
                        channels={mesh.channelOptions}
                        value={row.channelId}
                        onValueChange={(value) => updateGroupRow(row.key, { channelId: value })}
                      />
                    </Field>
                    <Field>
                      <FieldLabel>Language</FieldLabel>
                      <LanguageSelect
                        languages={languageOptions}
                        value={row.language}
                        onValueChange={(value) => updateGroupRow(row.key, { language: value })}
                      />
                    </Field>
                    <Button
                      type="button"
                      variant="outline"
                      disabled={resolvedGroupRows.length <= 2 || busy}
                      onClick={() => removeGroupRow(row.key)}
                      aria-label={`Remove channel ${index + 1}`}
                    >
                      <XIcon data-icon="inline-start" />
                      Remove
                    </Button>
                  </div>
                ))}
              </FieldGroup>
              <div className={styles.buttonRow}>
                <Button type="button" variant="outline" disabled={busy || mesh.channelOptions.length <= resolvedGroupRows.length} onClick={addGroupRow}>
                  <PlusIcon data-icon="inline-start" />
                  Add channel
                </Button>
                {isEditingGroup ? (
                  <Button type="button" variant="outline" disabled={busy} onClick={resetGroupEditor}>
                    <XIcon data-icon="inline-start" />
                    Cancel edit
                  </Button>
                ) : null}
                <Button type="button" disabled={!canCreateGroup} onClick={() => (isEditingGroup ? updateGroup.mutate() : createGroup.mutate())}>
                  {isEditingGroup ? <PencilIcon data-icon="inline-start" /> : <LanguagesIcon data-icon="inline-start" />}
                  {isEditingGroup ? "Save mesh" : "Create mesh"}
                </Button>
              </div>
            </FieldSet>
          </div>

          <div style={{ display: "grid" }}>
                {meshMap.length > 0 && (
                  <TranslationMeshMap
                    title={meshMap[activeMeshPageIndex % meshMap.length]?.title ?? "Translation Mesh"}
                    nodes={meshMap[activeMeshPageIndex % meshMap.length]?.nodes ?? []}
                    routes={meshMap[activeMeshPageIndex % meshMap.length]?.routes ?? []}
                    activeRouteId={activeMeshRouteId}
                    totalPages={meshMap.length}
                    currentPage={activeMeshPageIndex % meshMap.length}
                    onPageChange={setActiveMeshPageIndex}
                    onNodeSelect={(node) => {
                      setSourceChannelId(node.id);
                      setSourceLanguage(node.language);
                    }}
                    onRouteSelect={(route) => setActiveMeshRouteId(route.id)}
                  />
                )}
          </div>
        </div>

        <GlassPanel title="Single routes" description="One-way translation paths.">
          {mesh.routes.length > 0 ? (
            <Table className={styles.sourceTable}>
              <TableHeader>
                <TableRow>
                  <TableHead>Route</TableHead>
                  <TableHead>Languages</TableHead>
                  <TableHead>Status</TableHead>
                  <TableHead>Actions</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {mesh.routes.map((route) => (
                  <TableRow key={route.id}>
                    <TableCell>
                      <span className={styles.textPickButton}>
                        <strong>{channelNameForId(mesh.channelOptions, route.source_channel_id)}</strong>
                        <small>to {channelNameForId(mesh.channelOptions, route.target_channel_id)}</small>
                      </span>
                    </TableCell>
                    <TableCell>
                      {languageLabel(route.source_language)} to {languageLabel(route.target_language)}
                    </TableCell>
                    <TableCell>
                      <StatusPill state={route.enabled ? "ready" : "watch"}>{route.enabled ? "Enabled" : "Paused"}</StatusPill>
                    </TableCell>
                    <TableCell>
                      <div className={styles.actionButtons}>
                        <Button type="button" size="sm" variant="outline" disabled={!canWrite || busy} onClick={() => testRoute.mutate(route.id)}>
                          <EyeIcon data-icon="inline-start" />
                          Test
                        </Button>
                        <Button
                          type="button"
                          size="sm"
                          variant="outline"
                          disabled={!canWrite || busy}
                          onClick={() => patchRoute.mutate({ id: route.id, enabled: !route.enabled })}
                        >
                          {route.enabled ? <PowerOffIcon data-icon="inline-start" /> : <PowerIcon data-icon="inline-start" />}
                          {route.enabled ? "Pause" : "Enable"}
                        </Button>
                        <Button type="button" size="sm" variant="destructive" disabled={!canWrite || busy} onClick={() => deleteRoute.mutate(route.id)}>
                          <Trash2Icon data-icon="inline-start" />
                          Delete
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
                  <AlertTriangleIcon />
                </EmptyMedia>
                <EmptyTitle>No translation routes yet</EmptyTitle>
                <EmptyDescription>Create a route above, then run a Rust test mode delivery test.</EmptyDescription>
              </EmptyHeader>
            </Empty>
          )}
        </GlassPanel>

        <GlassPanel title="Linked meshes" description="Multi-channel translation fanouts.">
          {mesh.groups.length > 0 ? (
            <Table className={styles.eventTable}>
              <TableHeader>
                <TableRow>
                  <TableHead>Mesh</TableHead>
                  <TableHead>Channels</TableHead>
                  <TableHead>Status</TableHead>
                  <TableHead>Actions</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {mesh.groups.map((item) => (
                  <TableRow key={item.group.id}>
                    <TableCell>
                      <span className={styles.textPickButton}>
                        <strong>{item.group.name}</strong>
                        <small>{item.channels.length} channel(s)</small>
                      </span>
                    </TableCell>
                    <TableCell>
                      <div className={styles.channelRow}>
                        {item.channels.map((channel) => (
                          <span key={`${item.group.id}-${channel.channel_id}`}>
                            <b>{languageLabel(channel.language)}</b>
                            <small>{channelNameForId(mesh.channelOptions, channel.channel_id)}</small>
                          </span>
                        ))}
                      </div>
                    </TableCell>
                    <TableCell>
                      <StatusPill state={item.group.enabled ? "ready" : "watch"}>
                        {item.group.enabled ? "Enabled" : "Paused"}
                      </StatusPill>
                    </TableCell>
                    <TableCell>
                      <div className={styles.actionButtons}>
                        <Button type="button" size="sm" variant="outline" disabled={!canWrite || busy} onClick={() => editGroup(item)}>
                          <PencilIcon data-icon="inline-start" />
                          Edit
                        </Button>
                        <Button type="button" size="sm" variant="outline" disabled={!canWrite || busy} onClick={() => testGroup.mutate(item)}>
                          <SendIcon data-icon="inline-start" />
                          Test
                        </Button>
                        <Button
                          type="button"
                          size="sm"
                          variant="outline"
                          disabled={!canWrite || busy}
                          onClick={() => patchGroup.mutate({ id: item.group.id, enabled: !item.group.enabled })}
                        >
                          {item.group.enabled ? <PowerOffIcon data-icon="inline-start" /> : <PowerIcon data-icon="inline-start" />}
                          {item.group.enabled ? "Pause" : "Enable"}
                        </Button>
                        <Button type="button" size="sm" variant="destructive" disabled={!canWrite || busy} onClick={() => deleteGroup.mutate(item.group.id)}>
                          <Trash2Icon data-icon="inline-start" />
                          Delete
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
                  <LanguagesIcon />
                </EmptyMedia>
                <EmptyTitle>No linked meshes yet</EmptyTitle>
                <EmptyDescription>Create a mesh group above to record a real Rust fanout configuration.</EmptyDescription>
              </EmptyHeader>
            </Empty>
          )}
        </GlassPanel>
      </main>

      <aside className={styles.studioRail}>
        <LiveDiscordCard
          title="Translation state"
          detail="Routes stay in test mode or paused until the owner explicitly enables them."
          state={mesh.routesState}
          indicators={[
            { label: mesh.providerLabel, state: mesh.providerState },
            { label: mesh.groupsStatusLabel, state: mesh.groupsState },
            { label: mesh.routesStatusLabel, state: mesh.routesState },
          ]}
        />
        
        <GlassPanel title="Proof checklist" description="Only blocked or proof-needed states should pull owner attention.">
          <ProofChecklist
            items={[
              {
                label: "Owner session",
                detail: canWrite ? "Signed owner session can create routes and queue tests." : "Sign in before write controls unlock.",
                state: canWrite ? "ready" : "needs-proof",
              },
              {
                label: "Provider health",
                detail: mesh.providerDetail,
                state: mesh.providerState,
              },
              {
                label: "Mesh doctor",
                detail: mesh.doctorDetail,
                state: mesh.doctorState,
              },
            ] satisfies ProofItem[]}
          />
        </GlassPanel>

        {!canWrite ? (
          <Alert className={styles.resultAlert}>
            <LockKeyholeIcon />
            <AlertTitle>Discord login required</AlertTitle>
            <AlertDescription>Route, mesh, and test mode write controls require the signed admin session.</AlertDescription>
          </Alert>
        ) : null}

        {notice ? (
          <Alert className={styles.resultAlert} variant={notice.state === "blocked" ? "destructive" : "default"}>
            <StatusIcon state={notice.state} />
            <AlertTitle>{notice.title}</AlertTitle>
            <AlertDescription>{notice.detail}</AlertDescription>
          </Alert>
        ) : null}
      </aside>
    </div>
  );
}

export function TranslationMeshPreview({
  overview,
  session,
}: {
  overview: AdminOverview;
  session: AdminSession;
}) {
  const mesh = useTranslationMeshData(overview.guildId);
  const [message, setMessage] = useState("Welcome to the test mesh. Reply in your language and TJARVIS will fan it out.");
  const [sourceLanguage, setSourceLanguage] = useState("en");
  const [targetLanguage, setTargetLanguage] = useState("fr");
  const [notice, setNotice] = useState<ActionNotice | null>(null);
  const [translatedText, setTranslatedText] = useState("");
  const safeSource = safeLanguage(sourceLanguage, mesh.languageOptions, "en");
  const safeTarget = safeLanguage(targetLanguage, mesh.languageOptions, "fr", safeSource);

  const manualTest = useMutation({
    mutationFn: () =>
      requestTranslationApi<ManualTranslationTestPayload>("translation/test", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          source_language: safeSource,
          target_language: safeTarget,
          text: message,
        }),
      }),
    onSuccess: (result) => {
      setNotice(
        noticeFromResult("Translation test complete", result, (payload) => {
          const text = payload?.translated_text ?? "";
          setTranslatedText(text);
          return text
            ? `${payload?.input_chars ?? 0} input chars translated to ${payload?.output_chars ?? 0} output chars.`
            : "Rust completed the translation test.";
        })
      );
    },
  });

  return (
    <div className={cn(styles.previewPanel, styles.translationPreviewPanel)} data-testid="translation-preview-panel">
      <section className={styles.livePanel}>
        <div className={styles.panelHead}>
          <div>
            <p className="context-label">Rust Translation Test</p>
            <h3>Provider-backed preview</h3>
          </div>
          <StatusPill state={mesh.providerState}>{mesh.providerLabel}</StatusPill>
        </div>
        <FieldSet className={styles.actionConsole}>
          <FieldLegend>Manual translation</FieldLegend>
          <FieldDescription>Calls the Rust translation provider endpoint. This does not post to Discord.</FieldDescription>
          <FieldGroup className={styles.formGrid}>
            <Field>
              <FieldLabel>Source language</FieldLabel>
              <LanguageSelect languages={mesh.languageOptions} value={safeSource} onValueChange={setSourceLanguage} />
            </Field>
            <Field>
              <FieldLabel>Target language</FieldLabel>
              <LanguageSelect languages={mesh.languageOptions} value={safeTarget} onValueChange={setTargetLanguage} />
            </Field>
            <Field className={styles.fullSpan}>
              <FieldLabel htmlFor="translation-preview-message">Source message</FieldLabel>
              <Textarea
                id="translation-preview-message"
                data-testid="translation-preview-message"
                value={message}
                onChange={(event) => setMessage(event.target.value)}
              />
            </Field>
          </FieldGroup>
          <div className={styles.buttonRow}>
            <Button type="button" disabled={!session.authenticated || manualTest.isPending || !message.trim()} onClick={() => manualTest.mutate()}>
              <SendIcon data-icon="inline-start" />
              Run Rust test
            </Button>
          </div>
        </FieldSet>
        {notice ? (
          <Alert className={styles.resultAlert} variant={notice.state === "blocked" ? "destructive" : "default"}>
            <StatusIcon state={notice.state} />
            <AlertTitle>{notice.title}</AlertTitle>
            <AlertDescription>{notice.detail}</AlertDescription>
          </Alert>
        ) : null}
      </section>

      <section className={styles.discordPreviewCard} aria-label="Translation Discord preview">
        <div className={styles.discordMessage}>
          <strong>Member in #{mesh.primaryChannelLabel}</strong>
          <p>{message}</p>
        </div>
        <div className={cn(styles.discordMessage, styles.translated)}>
          <strong>TJARVIS Translation Webhook</strong>
          <p>{translatedText || `[${languageLabel(safeTarget)} waiting for Rust test] ${message}`}</p>
          <small>
            {translatedText
              ? "Translated by the Rust provider endpoint."
              : "Run the signed Rust test to replace this preview with provider output."}
          </small>
        </div>
      </section>
    </div>
  );
}

export function TranslationMeshProof({
  overview,
  session,
}: {
  overview: AdminOverview;
  session: AdminSession;
}) {
  const mesh = useTranslationMeshData(overview.guildId);

  const proofRows = [
    {
      label: "Admin session",
      detail: session.authenticated
        ? `${session.username ?? "Discord user"} can run Rust translation writes.`
        : "Discord login is required before write controls are enabled.",
      state: session.authenticated ? "ready" : "needs-proof",
    },
    {
      label: "Provider health",
      detail: mesh.providerDetail,
      state: mesh.providerState,
    },
    {
      label: "Mesh doctor",
      detail: mesh.doctorDetail,
      state: mesh.doctorState,
    },
    {
      label: "Message-link receipts",
      detail: mesh.messageLinkDetail,
      state: mesh.messageLinkState,
    },
    {
      label: "Reaction mirror receipts",
      detail: mesh.reactionMirrorDetail,
      state: mesh.reactionMirrorState,
    },
  ] satisfies Array<{ label: string; detail: string; state: ReadinessState }>;

  return (
    <div className={styles.proofPanel} data-testid="translation-proof-panel">
      <div className={styles.proofGrid}>
        {proofRows.map((row) => (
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
      <Alert className={styles.resultAlert}>
        <RadioTowerIcon />
        <AlertTitle>Rust-backed proof path</AlertTitle>
        <AlertDescription>
          Configurations can create routes, create mesh groups, and record test mode delivery receipts through Rust.
        </AlertDescription>
      </Alert>
    </div>
  );
}

function buildTranslationMeshMap(
  groups: TranslationGroupBundle[],
  routes: TranslationRouteRecord[],
  draftRows: MeshChannelDraft[],
  channels: DiscordChannelRecord[]
): Array<{ id: string; title: string; nodes: MeshNode[]; routes: MeshRoute[] }> {
  const meshes: Array<{ id: string; title: string; nodes: MeshNode[]; routes: MeshRoute[] }> = [];

  // 1. Single routes (grouped into one "Point-to-Point Routes" mesh)
  if (routes.length > 0) {
    const nodeMap = new Map<string, DraftNode>();
    const mapRoutes: MeshRoute[] = [];
    for (const route of routes) {
      addNode(nodeMap, {
        id: route.source_channel_id,
        label: channelNameForId(channels, route.source_channel_id),
        detail: route.webhook_id ? "Webhook ready" : "Webhook proof needed",
        language: route.source_language,
        state: route.enabled ? (route.webhook_id ? "live" : "needs-proof") : "paused",
      });
      addNode(nodeMap, {
        id: route.target_channel_id,
        label: channelNameForId(channels, route.target_channel_id),
        detail: route.webhook_id ? "Receives translated posts" : "Webhook proof needed",
        language: route.target_language,
        state: route.enabled ? (route.webhook_id ? "live" : "needs-proof") : "paused",
      });
      mapRoutes.push({
        id: route.id,
        from: route.source_channel_id,
        to: route.target_channel_id,
        label: `${languageLabel(route.source_language)} -> ${languageLabel(route.target_language)}`,
        state: route.enabled ? (route.webhook_id ? "live" : "needs-proof") : "paused",
      });
    }
    meshes.push({
      id: "point-to-point",
      title: "Point-to-Point Routes",
      nodes: positionNodes(Array.from(nodeMap.values())),
      routes: mapRoutes,
    });
  }

  // 2. Groups (each gets its own mesh page)
  for (const bundle of groups) {
    const nodeMap = new Map<string, DraftNode>();
    const mapRoutes: MeshRoute[] = [];
    for (const channel of bundle.channels) {
      addNode(nodeMap, {
        id: channel.channel_id,
        label: channelNameForId(channels, channel.channel_id),
        detail: bundle.group.name,
        language: channel.language,
        state: bundle.group.enabled ? (channel.webhook_id ? "live" : "needs-proof") : "paused",
      });
    }
    for (let sourceIndex = 0; sourceIndex < bundle.channels.length; sourceIndex += 1) {
      for (let targetIndex = sourceIndex + 1; targetIndex < bundle.channels.length; targetIndex += 1) {
        const source = bundle.channels[sourceIndex];
        const target = bundle.channels[targetIndex];
        const ready = Boolean(source.webhook_id && target.webhook_id);
        mapRoutes.push({
          id: `group-${bundle.group.id}-${source.channel_id}-${target.channel_id}`,
          from: source.channel_id,
          to: target.channel_id,
          label: `${languageLabel(source.language)} <-> ${languageLabel(target.language)}`,
          state: bundle.group.enabled ? (ready ? "live" : "needs-proof") : "paused",
        });
      }
    }
    meshes.push({
      id: `group-${bundle.group.id}`,
      title: bundle.group.name,
      nodes: positionNodes(Array.from(nodeMap.values())),
      routes: mapRoutes,
    });
  }

  // 3. Draft (if nothing else, or we just want to show the draft)
  if (meshes.length === 0) {
    const nodeMap = new Map<string, DraftNode>();
    const mapRoutes: MeshRoute[] = [];
    for (const row of draftRows.filter((item) => item.channelId && item.language)) {
      addNode(nodeMap, {
        id: row.channelId,
        label: channelNameForId(channels, row.channelId),
        detail: "Draft route",
        language: row.language,
        state: "test",
      });
    }
    const draftNodes = Array.from(nodeMap.values());
    for (let sourceIndex = 0; sourceIndex < draftNodes.length; sourceIndex += 1) {
      for (let targetIndex = sourceIndex + 1; targetIndex < draftNodes.length; targetIndex += 1) {
        mapRoutes.push({
          id: `draft-${draftNodes[sourceIndex].id}-${draftNodes[targetIndex].id}`,
          from: draftNodes[sourceIndex].id,
          to: draftNodes[targetIndex].id,
          label: `${languageLabel(draftNodes[sourceIndex].language)} <-> ${languageLabel(draftNodes[targetIndex].language)}`,
          state: "test",
        });
      }
    }
    meshes.push({
      id: "draft",
      title: "Draft Mesh",
      nodes: positionNodes(draftNodes),
      routes: mapRoutes,
    });
  }

  return meshes;
}

function positionNodes(nodesArray: DraftNode[]): MeshNode[] {
  const languages = Array.from(new Set(nodesArray.map((n) => n.language))).sort();
  
  return nodesArray.map((node) => {
    const langIndex = languages.indexOf(node.language);
    const langNodes = nodesArray.filter((n) => n.language === node.language);
    const nodeIndex = langNodes.findIndex((n) => n.id === node.id);
    
    const x = languages.length <= 1 ? 50 : 20 + (60 * langIndex) / (languages.length - 1);
    const y = langNodes.length <= 1 ? 50 : 20 + (60 * nodeIndex) / (langNodes.length - 1);
    
    return { ...node, x, y };
  });
}

type DraftNode = Omit<MeshNode, "x" | "y">;

function addNode(
  nodeMap: Map<string, DraftNode>,
  node: DraftNode
) {
  const existing = nodeMap.get(node.id);
  if (!existing || meshStateScore(node.state ?? "test") > meshStateScore(existing.state ?? "test")) {
    nodeMap.set(node.id, node);
  }
}

function meshStateScore(state: MeshRouteState) {
  return {
    failed: 5,
    "needs-proof": 4,
    live: 3,
    test: 2,
    paused: 1,
  }[state];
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
  const selectValue = value || noChannelValue;
  return (
    <Select
      value={selectValue}
      onValueChange={(nextValue) => {
        if (nextValue !== noChannelValue) {
          onValueChange(nextValue);
        }
      }}
      disabled={channels.length === 0}
    >
      <SelectTrigger className={styles.selectTrigger}>
        <SelectValue placeholder={channels.length > 0 ? "Select channel" : "No cached channels"} />
      </SelectTrigger>
      <SelectContent>
        <SelectGroup>
          {channels.length === 0 ? (
            <SelectItem value={noChannelValue} disabled>
              No cached channels
            </SelectItem>
          ) : null}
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

function LanguageSelect({
  languages,
  value,
  onValueChange,
}: {
  languages: string[];
  value: string;
  onValueChange: (value: string) => void;
}) {
  const selectValue = value || noLanguageValue;
  return (
    <Select
      value={selectValue}
      onValueChange={(nextValue) => {
        if (nextValue !== noLanguageValue) {
          onValueChange(nextValue);
        }
      }}
    >
      <SelectTrigger className={styles.selectTrigger}>
        <SelectValue placeholder="Language" />
      </SelectTrigger>
      <SelectContent>
        <SelectGroup>
          {languages.length === 0 ? (
            <SelectItem value={noLanguageValue} disabled>
              No languages
            </SelectItem>
          ) : null}
          {languages.map((language) => (
            <SelectItem value={language} key={language}>
              {languageLabel(language)}
            </SelectItem>
          ))}
        </SelectGroup>
      </SelectContent>
    </Select>
  );
}

function useTranslationMeshData(guildId: string) {
  const guild = encodeURIComponent(guildId);
  const groupsQuery = useTranslationQuery<TranslationGroupsPayload>(`translation/groups?guild_id=${guild}`);
  const routesQuery = useTranslationQuery<TranslationRoutesPayload>(`translation/routes?guild_id=${guild}`);
  const channelsQuery = useTranslationQuery<DiscordChannelsPayload>(`discord/guilds/${guild}/channels`);
  const providerQuery = useTranslationQuery<ProviderHealthPayload>("translation/provider/health");
  const doctorQuery = useTranslationQuery<TranslationDoctorPayload>(`translation/mesh/doctor?guild_id=${guild}`);
  const messageLinksQuery = useTranslationQuery<ReceiptPayload>(`translation/message-links?guild_id=${guild}&limit=10`);
  const reactionMirrorsQuery = useTranslationQuery<ReceiptPayload>(`translation/reaction-mirrors?guild_id=${guild}&limit=10`);

  const groups = useMemo(
    () => (groupsQuery.data?.ok ? groupsQuery.data.payload?.groups ?? [] : []),
    [groupsQuery.data]
  );
  const routes = useMemo(
    () => (routesQuery.data?.ok ? routesQuery.data.payload?.routes ?? [] : []),
    [routesQuery.data]
  );
  const channels = useMemo(
    () => (channelsQuery.data?.ok ? channelsQuery.data.payload?.channels ?? [] : []),
    [channelsQuery.data]
  );
  const channelOptions = useMemo(
    () =>
      channels
        .filter((channel) => channel.bot_can_view && isTranslationTextChannel(channel))
        .sort((left, right) => channelLabel(left).localeCompare(channelLabel(right))),
    [channels]
  );

  const languageOptions = useMemo(() => {
    const languages = new Set<string>();
    for (const group of groups) {
      for (const channel of group.channels) {
        languages.add(channel.language);
      }
    }
    for (const route of routes) {
      languages.add(route.source_language);
      languages.add(route.target_language);
    }
    for (const language of providerQuery.data?.payload?.supported_languages ?? []) {
      languages.add(language.code);
    }
    for (const language of fallbackLanguages) {
      languages.add(language);
    }
    return Array.from(languages).filter(Boolean).sort();
  }, [groups, providerQuery.data, routes]);

  const primaryChannelLabel = groups[0]?.channels[0]?.channel_id
    ? shortChannel(groups[0].channels[0].channel_id)
    : channelOptions[0]
      ? channelLabel(channelOptions[0])
      : "source";

  const provider = providerQuery.data;
  const doctor = doctorQuery.data;
  const messageLinks = messageLinksQuery.data;
  const reactionMirrors = reactionMirrorsQuery.data;

  return {
    groups,
    routes,
    channels,
    channelOptions,
    languageOptions,
    primaryChannelLabel,
    groupsState: stateFromResult(groupsQuery.data, groupsQuery.isFetching),
    routesState: stateFromResult(routesQuery.data, routesQuery.isFetching),
    channelsState: stateFromResult(channelsQuery.data, channelsQuery.isFetching),
    groupsStatusLabel: labelFromResult(groupsQuery.data, groupsQuery.isFetching),
    routesStatusLabel: labelFromResult(routesQuery.data, routesQuery.isFetching),
    providerState: provider?.ok && provider.payload?.status === "ok" ? "ready" : stateFromResult(provider, providerQuery.isFetching),
    providerLabel: provider?.ok ? provider.payload?.provider ?? "Provider" : labelFromResult(provider, providerQuery.isFetching),
    providerDetail: provider?.ok
      ? `${provider.payload?.provider ?? "Provider"} is ${provider.payload?.status ?? "unknown"}${
          typeof provider.payload?.latency_ms === "number" ? ` at ${provider.payload.latency_ms}ms` : ""
        }.`
      : protectedDetail(provider, "Provider health has not loaded."),
    doctorState: stateFromResult(doctor, doctorQuery.isFetching),
    doctorDetail: doctor?.ok
      ? `Mesh doctor status is ${doctor.payload?.status ?? "unknown"} with ${doctor.payload?.issues?.length ?? 0} issue(s).`
      : protectedDetail(doctor, "Mesh doctor has not loaded."),
    messageLinkState: stateFromResult(messageLinks, messageLinksQuery.isFetching),
    messageLinkDetail: messageLinks?.ok
      ? `${messageLinks.payload?.links?.length ?? 0} message-link receipt(s) are visible.`
      : protectedDetail(messageLinks, "Message-link receipts have not loaded."),
    reactionMirrorState: stateFromResult(reactionMirrors, reactionMirrorsQuery.isFetching),
    reactionMirrorDetail: reactionMirrors?.ok
      ? `${reactionMirrors.payload?.mirrors?.length ?? 0} reaction mirror receipt(s) are visible.`
      : protectedDetail(reactionMirrors, "Reaction mirror receipts have not loaded."),
  };
}

function useTranslationQuery<T>(path: string) {
  return useQuery({
    queryKey: ["translation-mesh-workbench", path],
    queryFn: () => fetchTranslationApi<T>(path),
    staleTime: 20_000,
    retry: false,
  });
}

async function fetchTranslationApi<T>(path: string): Promise<ApiResult<T>> {
  return requestTranslationApi<T>(path, { method: "GET" });
}

async function requestTranslationApi<T>(path: string, init: RequestInit): Promise<ApiResult<T>> {
  const response = await fetch(`/api/tjarvis/${path}`, {
    ...init,
    cache: "no-store",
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
    error: payload && typeof payload === "object" && "error" in payload
      ? String((payload as { error?: unknown }).error)
      : undefined,
  };
}

function noticeFromResult<T>(title: string, result: ApiResult<T>, successDetail: (payload: T | null) => string): ActionNotice {
  return {
    state: result.ok ? "ready" : result.status === 401 || result.status === 403 ? "needs-proof" : "blocked",
    title: result.ok ? title : `${title} failed`,
    detail: result.ok ? successDetail(result.payload) : result.error ?? `Rust returned HTTP ${result.status}.`,
  };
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
    return "Rust data";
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
    return "Protected Rust data. Sign in once from the sidebar to inspect it.";
  }
  return result.error ?? `Rust returned HTTP ${result.status}.`;
}

function proofLabel(state: ReadinessState) {
  if (state === "ready") {
    return "Ready";
  }
  if (state === "needs-proof") {
    return "Locked";
  }
  if (state === "blocked") {
    return "Blocked";
  }
  return "Watch";
}

function safeLanguage(value: string, languages: string[], fallback: string, avoid?: string) {
  if (value && value !== avoid && languages.includes(value)) {
    return value;
  }
  return languages.find((language) => language !== avoid) ?? fallback;
}

function safeChannelId(value: string, channels: DiscordChannelRecord[], index: number, avoid?: string) {
  if (value && value !== avoid && channels.some((channel) => channel.channel_id === value)) {
    return value;
  }
  return channels.find((channel) => channel.channel_id !== avoid)?.channel_id ?? channels[index]?.channel_id ?? "";
}

function createMeshDraftRow(channelId = "", language = ""): MeshChannelDraft {
  return {
    key: `mesh-row-${Date.now()}-${Math.random().toString(36).slice(2)}`,
    channelId,
    language,
  };
}

function defaultMeshDraftRows(): MeshChannelDraft[] {
  return [
    { key: "create-mesh-row-1", channelId: "", language: "en" },
    { key: "create-mesh-row-2", channelId: "", language: "fr" },
  ];
}

function draftRowsFromGroup(item: TranslationGroupBundle): MeshChannelDraft[] {
  const rows = item.channels.map((channel, index) => ({
    key: `${item.group.id}-${channel.channel_id}-${index}`,
    channelId: channel.channel_id,
    language: channel.language,
  }));
  while (rows.length < 2) {
    rows.push(createMeshDraftRow("", fallbackLanguages[rows.length] ?? fallbackLanguages[0]));
  }
  return rows;
}

function resolveMeshDraftRows(
  rows: MeshChannelDraft[],
  channels: DiscordChannelRecord[],
  languages: string[]
): MeshChannelDraft[] {
  const usedChannels = new Set<string>();
  return rows.map((row, index) => {
    const fallbackLanguage = fallbackLanguages[index] ?? languages[0] ?? fallbackLanguages[0];
    const language = safeLanguage(row.language, languages, fallbackLanguage);
    let channelId = "";
    if (row.channelId && !usedChannels.has(row.channelId) && channels.some((channel) => channel.channel_id === row.channelId)) {
      channelId = row.channelId;
    } else {
      channelId = channels.find((channel) => !usedChannels.has(channel.channel_id))?.channel_id ?? "";
    }
    if (channelId) {
      usedChannels.add(channelId);
    }
    return { ...row, channelId, language };
  });
}

function meshChannelsFromRows(rows: MeshChannelDraft[]) {
  return rows
    .filter((row) => row.channelId && row.language)
    .map((row) => ({
      channel_id: row.channelId,
      language: row.language,
    }));
}

function hasUniqueChannels(channels: Array<{ channel_id: string }>) {
  return new Set(channels.map((channel) => channel.channel_id)).size === channels.length;
}

function isTranslationTextChannel(channel: DiscordChannelRecord) {
  return ["text", "announcement", "guild_text", "news"].includes(channel.kind);
}

function languageLabel(value: unknown) {
  return typeof value === "string" && value.trim() ? value.trim().toUpperCase() : "N/A";
}

function routeSummary(route: TranslationRouteRecord) {
  return `${languageLabel(route.source_language)} ${shortChannel(route.source_channel_id)} to ${languageLabel(route.target_language)} ${shortChannel(route.target_channel_id)}`;
}

function channelNameForId(channels: DiscordChannelRecord[], channelId?: string) {
  const channel = channels.find((item) => item.channel_id === channelId);
  if (channel?.name) {
    return `#${channel.name}`;
  }
  return shortChannel(channelId);
}

function channelLabel(channel: DiscordChannelRecord) {
  const channelId = typeof channel.channel_id === "string" ? channel.channel_id : "";
  const name = typeof channel.name === "string" && channel.name ? `#${channel.name}` : shortChannel(channelId);
  const canSend = typeof channel.bot_can_send_messages === "boolean" ? channel.bot_can_send_messages : false;
  const canManageWebhooks =
    typeof channel.bot_can_manage_webhooks === "boolean" ? channel.bot_can_manage_webhooks : false;
  const flags = [
    canSend ? "send" : "no-send",
    canManageWebhooks ? "webhooks" : "no-webhooks",
  ];
  return `${name} (${flags.join(", ")})`;
}

function shortChannel(channelId?: string) {
  const safeChannelId = typeof channelId === "string" ? channelId : "";
  return `#...${safeChannelId.slice(-6)}`;
}
