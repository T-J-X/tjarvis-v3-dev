"use client";

import { useMemo, useState } from "react";
import {
  AlertTriangleIcon,
  CheckCircle2Icon,
  CommandIcon,
  EyeIcon,
  LinkIcon,
  PlusIcon,
  PowerIcon,
  PowerOffIcon,
  SaveIcon,
  ShieldCheckIcon,
} from "lucide-react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { ToastBridge } from "@/components/shared/toast-bridge";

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
import { StatusIcon, StatusPill, recordStatusLabel, type ReadinessState } from "@/components/shared/status";
import { StudioLifecyclePreview, StudioWorkflowStrip } from "@/components/studio/studio-workflow";

import styles from "./studio-workbench.module.css";

type ApiResult<T> = {
  ok: boolean;
  status: number;
  payload: T | null;
  error?: string;
};

type DiscordChannelRecord = {
  channel_id: string;
  name: string | null;
  kind: string;
  bot_can_view: boolean;
  bot_can_send_messages: boolean;
  bot_can_manage_webhooks: boolean;
  last_error: string | null;
};

type CustomCommandTemplate = {
  content?: string;
};

type CustomCommandRecord = {
  id: string;
  guild_id: string;
  name: string;
  enabled: boolean;
  current_version: number;
  config: Record<string, unknown>;
  created_at: string;
  updated_at: string;
};

type CustomCommandVersionRecord = {
  id: string;
  custom_command_id: string;
  version: number;
  template: CustomCommandTemplate;
  created_at: string;
  updated_at: string;
};

type CustomCommandListItem = {
  command: CustomCommandRecord;
  version?: CustomCommandVersionRecord | null;
};

type AliasRecord = {
  id: string;
  guild_id: string;
  alias: string;
  target: string;
  enabled: boolean;
  created_at: string;
  updated_at: string;
};

type WebhookDeliveryRecord = {
  id?: string;
  channel_id?: string | null;
  module_key?: string;
  status?: string;
  dry_run?: boolean;
  created_at?: string;
};

type CommandsPayload = {
  commands?: CustomCommandRecord[];
  items?: CustomCommandListItem[];
};

type AliasesPayload = {
  aliases?: AliasRecord[];
};

type DiscordChannelsPayload = {
  channels?: DiscordChannelRecord[];
};

type WebhookDeliveriesPayload = {
  deliveries?: WebhookDeliveryRecord[];
};

type CommandCreatePayload = {
  command?: CustomCommandRecord;
  version?: CustomCommandVersionRecord;
};

type CommandPatchPayload = {
  command?: CustomCommandRecord;
  version?: CustomCommandVersionRecord | null;
};

type CommandTestPayload = {
  command_id?: string;
  usage_id?: string;
  delivery_id?: string;
  dry_run?: boolean;
  preview?: {
    content?: string;
  };
};

type AliasPatchPayload = {
  alias?: AliasRecord;
};

type ActionNotice = {
  state: ReadinessState;
  title: string;
  detail: string;
};

const defaultCommandContent = "Hi {mention}, welcome to {guild_id}. Args: {args}";

export function CommandsWorkbench({
  overview,
  session,
}: {
  overview: AdminOverview;
  session: AdminSession;
}) {
  const queryClient = useQueryClient();
  const data = useCommandsData(overview.guildId);
  const canWrite = session.authenticated;
  const [selectedCommandId, setSelectedCommandId] = useState("");
  const [commandName, setCommandName] = useState("hello");
  const [commandContent, setCommandContent] = useState(defaultCommandContent);
  const [commandEnabled, setCommandEnabled] = useState(false);
  const [selectedAliasId, setSelectedAliasId] = useState("");
  const [aliasName, setAliasName] = useState("hi");
  const [aliasTarget, setAliasTarget] = useState("hello");
  const [aliasEnabled, setAliasEnabled] = useState(false);
  const [channelId, setChannelId] = useState("");
  const [testUserId, setTestUserId] = useState(session.user_id ?? "123456789012345678");
  const [testUsername, setTestUsername] = useState(session.username ?? "Terry");
  const [testArgs, setTestArgs] = useState("rules");
  const [serverPreview, setServerPreview] = useState("");
  const [notice, setNotice] = useState<ActionNotice | null>(null);

  const activeCommandItem = selectedCommandId
    ? data.commandItems.find((item) => item.command.id === selectedCommandId) ?? null
    : null;
  const activeAlias = selectedAliasId
    ? data.aliases.find((alias) => alias.id === selectedAliasId) ?? null
    : null;
  const preferredChannelId = preferredCommandChannelId(data.channelOptions);
  const effectiveChannelId = safeChannelId(channelId, data.channelOptions, preferredChannelId);
  const commandPreview = serverPreview || renderLocalCommandTemplate(commandContent, overview.guildId, testUserId, testUsername, testArgs);
  const effectiveAliasTarget = aliasTarget.trim() || commandName.trim();

  function actorPayload() {
    return session.user_id ? { actor_user_id: session.user_id } : {};
  }

  async function refreshCommands() {
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: ["commands-workbench"] }),
      queryClient.invalidateQueries({ queryKey: ["admin-overview"] }),
    ]);
  }

  function report<T>(title: string, result: ApiResult<T>, successDetail: (payload: T | null) => string) {
    setNotice({
      state: result.ok ? "ready" : result.status === 401 || result.status === 403 ? "needs-proof" : "blocked",
      title: result.ok ? title : `${title} failed`,
      detail: result.ok ? successDetail(result.payload) : result.error ?? `Rust returned HTTP ${result.status}.`,
    });
    if (result.ok) {
      ToastBridge.success(title, { description: successDetail(result.payload) });
    } else {
      ToastBridge.error(title, { description: result.error ?? `Action failed (HTTP ${result.status})` });
    }
  }

  function selectCommand(item: CustomCommandListItem) {
    setSelectedCommandId(item.command.id);
    setCommandName(item.command.name);
    setCommandEnabled(item.command.enabled);
    setCommandContent(templateContent(item.version?.template));
    setAliasTarget(item.command.name);
    setServerPreview("");
  }

  function newCommandDraft() {
    setSelectedCommandId("");
    setCommandName("hello");
    setCommandEnabled(false);
    setCommandContent(defaultCommandContent);
    setServerPreview("");
  }

  function selectAlias(alias: AliasRecord) {
    setSelectedAliasId(alias.id);
    setAliasName(alias.alias);
    setAliasTarget(alias.target);
    setAliasEnabled(alias.enabled);
  }

  function newAliasDraft() {
    setSelectedAliasId("");
    setAliasName("hi");
    setAliasTarget(activeCommandItem?.command.name ?? commandName);
    setAliasEnabled(false);
  }

  const saveCommand = useMutation({
    mutationFn: () => {
      const body = {
        guild_id: overview.guildId,
        name: commandName.trim(),
        template: { content: commandContent },
        config: {
          source: "commands-studio",
          placeholders: ["guild_id", "user_id", "username", "mention", "args"],
        },
        enabled: commandEnabled,
        ...actorPayload(),
      };
      if (activeCommandItem) {
        return requestCommandsApi<CommandPatchPayload>(`commands/custom/${encodeURIComponent(activeCommandItem.command.id)}`, {
          method: "PATCH",
          headers: { "content-type": "application/json" },
          body: JSON.stringify(body),
        });
      }
      return requestCommandsApi<CommandCreatePayload>("commands/custom", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify(body),
      });
    },
    onSuccess: async (result) => {
      report(activeCommandItem ? "Command saved" : "Command created", result, (payload) => {
        const command = commandFromPayload(payload);
        const version = versionFromPayload(payload);
        if (command?.id) {
          setSelectedCommandId(command.id);
          setCommandName(command.name);
          setCommandEnabled(command.enabled);
          setAliasTarget(command.name);
        }
        return command
          ? `/${command.name} saved at version ${version?.version ?? command.current_version}.`
          : "Rust saved the command.";
      });
      if (result.ok) {
        await refreshCommands();
      }
    },
  });

  const toggleCommand = useMutation({
    mutationFn: ({ command, enabled }: { command: CustomCommandRecord; enabled: boolean }) =>
      requestCommandsApi<CommandPatchPayload>(`commands/custom/${encodeURIComponent(command.id)}`, {
        method: "PATCH",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          enabled,
          ...actorPayload(),
        }),
      }),
    onSuccess: async (result) => {
      report("Command status updated", result, (payload) => {
        const command = commandFromPayload(payload);
        if (command?.id && command.id === selectedCommandId) {
          setCommandEnabled(command.enabled);
        }
        return command ? `/${command.name} is ${command.enabled ? "enabled" : "paused"}.` : "Rust updated the command.";
      });
      if (result.ok) {
        await refreshCommands();
      }
    },
  });

  const testCommand = useMutation({
    mutationFn: (command: CustomCommandRecord) =>
      requestCommandsApi<CommandTestPayload>(`commands/custom/${encodeURIComponent(command.id)}/test`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          user_id: testUserId.trim(),
          username: testUsername.trim() || undefined,
          channel_id: effectiveChannelId,
          args: testArgs,
          ...actorPayload(),
        }),
      }),
    onSuccess: async (result) => {
      report("Render test recorded", result, (payload) => {
        if (payload?.preview?.content) {
          setServerPreview(payload.preview.content);
        }
        return payload?.delivery_id
          ? `Rust recorded test mode delivery ${payload.delivery_id}.`
          : "Rust rendered the command preview.";
      });
      if (result.ok) {
        await refreshCommands();
      }
    },
  });

  const saveAlias = useMutation({
    mutationFn: () => {
      const body = {
        guild_id: overview.guildId,
        alias: aliasName.trim(),
        target: effectiveAliasTarget,
        enabled: aliasEnabled,
        ...actorPayload(),
      };
      if (activeAlias) {
        return requestCommandsApi<AliasPatchPayload | AliasRecord>(`commands/aliases/${encodeURIComponent(activeAlias.id)}`, {
          method: "PATCH",
          headers: { "content-type": "application/json" },
          body: JSON.stringify(body),
        });
      }
      return requestCommandsApi<AliasPatchPayload | AliasRecord>("commands/aliases", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify(body),
      });
    },
    onSuccess: async (result) => {
      report(activeAlias ? "Alias saved" : "Alias created", result, (payload) => {
        const alias = aliasFromPayload(payload);
        if (alias?.id) {
          setSelectedAliasId(alias.id);
          setAliasName(alias.alias);
          setAliasTarget(alias.target);
          setAliasEnabled(alias.enabled);
        }
        return alias ? `/${alias.alias} points to /${alias.target}.` : "Rust saved the alias.";
      });
      if (result.ok) {
        await refreshCommands();
      }
    },
  });

  const toggleAlias = useMutation({
    mutationFn: ({ alias, enabled }: { alias: AliasRecord; enabled: boolean }) =>
      requestCommandsApi<AliasPatchPayload>(`commands/aliases/${encodeURIComponent(alias.id)}`, {
        method: "PATCH",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          enabled,
          ...actorPayload(),
        }),
      }),
    onSuccess: async (result) => {
      report("Alias status updated", result, (payload) => {
        const alias = aliasFromPayload(payload);
        if (alias?.id && alias.id === selectedAliasId) {
          setAliasEnabled(alias.enabled);
        }
        return alias ? `/${alias.alias} is ${alias.enabled ? "enabled" : "paused"}.` : "Rust updated the alias.";
      });
      if (result.ok) {
        await refreshCommands();
      }
    },
  });

  const busy =
    data.isFetching ||
    saveCommand.isPending ||
    toggleCommand.isPending ||
    testCommand.isPending ||
    saveAlias.isPending ||
    toggleAlias.isPending;

  return (
    <div className={cn(styles.workbench, styles.commandsWorkbench)} data-testid="commands-workbench">
      <section className={styles.livePanel}>
        <div className={styles.panelHead}>
          <div>
            <p className="context-label">Commands Studio</p>
            <h3>Custom replies and aliases</h3>
          </div>
          <StatusPill state={data.commandsState}>{data.commandsLabel}</StatusPill>
        </div>

        <div className={styles.statGrid}>
          <CommandStat label="Commands" value={String(data.commandItems.length)} state={data.commandsState} />
          <CommandStat label="Aliases" value={String(data.aliases.length)} state={data.aliasesState} />
          <CommandStat label="Render proofs" value={String(data.deliveries.length)} state={data.deliveriesState} />
        </div>

        <StudioWorkflowStrip
          label="Commands workflow"
          steps={[
            { label: "Configure", detail: "Command text", state: commandName.trim() && commandContent.trim() ? "ready" : "watch" },
            { label: "Preview", detail: "Discord reply", state: commandPreview.trim() ? "ready" : "watch" },
            { label: "Send test", detail: "Rust render", state: activeCommandItem ? "ready" : "needs-proof" },
            { label: "Proof", detail: "Receipt saved", state: data.deliveries.length > 0 ? "ready" : "watch" },
            { label: "Set live", detail: "Explicit enable", state: commandEnabled ? "ready" : "needs-proof" },
          ]}
        />

        <FieldSet className={styles.sourceForm}>
          <FieldLegend>{activeCommandItem ? "Edit command" : "Create command"}</FieldLegend>
          <FieldGroup className={styles.formGrid}>
            <Field>
              <FieldLabel htmlFor="commands-name">Command name</FieldLabel>
              <Input
                id="commands-name"
                value={commandName}
                maxLength={32}
                onChange={(event) => {
                  const nextName = normalizeCommandName(event.target.value);
                  setCommandName(nextName);
                  if (!activeAlias) {
                    setAliasTarget(nextName);
                  }
                }}
              />
              <FieldDescription>Lowercase letters, numbers, hyphen, or underscore.</FieldDescription>
            </Field>
            <Field>
              <FieldLabel>Status</FieldLabel>
              <ToggleGroup
                type="single"
                variant="outline"
                value={commandEnabled ? "enabled" : "paused"}
                onValueChange={(value) => {
                  if (value === "enabled" || value === "paused") {
                    setCommandEnabled(value === "enabled");
                  }
                }}
              >
                <ToggleGroupItem value="paused">Test mode</ToggleGroupItem>
                <ToggleGroupItem value="enabled">Enabled</ToggleGroupItem>
              </ToggleGroup>
            </Field>
            <Field className={styles.fullSpan}>
              <FieldLabel htmlFor="commands-template">Response template</FieldLabel>
              <Textarea
                id="commands-template"
                className={styles.payloadEditor}
                value={commandContent}
                onChange={(event) => {
                  setCommandContent(event.target.value);
                  setServerPreview("");
                }}
              />
              <FieldDescription>
                Placeholders: {"{mention}"}, {"{username}"}, {"{user_id}"}, {"{guild_id}"}, {"{args}"}.
              </FieldDescription>
            </Field>
            <Field>
              <FieldLabel>Test mode channel</FieldLabel>
              <ChannelSelect channels={data.channelOptions} value={effectiveChannelId} onValueChange={setChannelId} />
            </Field>
            <Field>
              <FieldLabel htmlFor="commands-args">Test args</FieldLabel>
              <Input
                id="commands-args"
                value={testArgs}
                onChange={(event) => {
                  setTestArgs(event.target.value);
                  setServerPreview("");
                }}
              />
            </Field>
            <Field>
              <FieldLabel htmlFor="commands-test-user">Test user id</FieldLabel>
              <Input
                id="commands-test-user"
                value={testUserId}
                onChange={(event) => {
                  setTestUserId(event.target.value);
                  setServerPreview("");
                }}
              />
            </Field>
            <Field>
              <FieldLabel htmlFor="commands-test-name">Test username</FieldLabel>
              <Input
                id="commands-test-name"
                value={testUsername}
                onChange={(event) => {
                  setTestUsername(event.target.value);
                  setServerPreview("");
                }}
              />
            </Field>
          </FieldGroup>
          <div className={styles.buttonRow}>
            <Button type="button" disabled={!canWrite || busy || !commandName.trim() || !commandContent.trim()} onClick={() => saveCommand.mutate()}>
              {activeCommandItem ? <SaveIcon data-icon="inline-start" /> : <PlusIcon data-icon="inline-start" />}
              {activeCommandItem ? "Save command" : "Create command"}
            </Button>
            <Button type="button" variant="outline" onClick={newCommandDraft}>
              New draft
            </Button>
            <Button
              type="button"
              variant="outline"
              disabled={!canWrite || busy || !activeCommandItem || !effectiveChannelId || !testUserId.trim()}
              onClick={() => activeCommandItem && testCommand.mutate(activeCommandItem.command)}
            >
              <EyeIcon data-icon="inline-start" />
              Render test
            </Button>
          </div>
        </FieldSet>

        {data.commandItems.length > 0 ? (
          <Table className={styles.sourceTable}>
            <TableHeader>
              <TableRow>
                <TableHead>Command</TableHead>
                <TableHead>Version</TableHead>
                <TableHead>Status</TableHead>
                <TableHead>Actions</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {data.commandItems.map((item) => (
                <TableRow data-state={item.command.id === selectedCommandId ? "selected" : undefined} key={item.command.id}>
                  <TableCell>
                    <button className={styles.textPickButton} type="button" onClick={() => selectCommand(item)}>
                      <strong>/{item.command.name}</strong>
                      <small>{templateContent(item.version?.template)}</small>
                    </button>
                  </TableCell>
                  <TableCell>v{item.version?.version ?? item.command.current_version}</TableCell>
                  <TableCell>
                    <StatusPill state={commandState(item.command)}>{item.command.enabled ? "Enabled" : "Test mode"}</StatusPill>
                  </TableCell>
                  <TableCell>
                    <div className={styles.actionButtons}>
                      <Button
                        type="button"
                        size="sm"
                        variant="outline"
                        disabled={!canWrite || busy}
                        onClick={() => toggleCommand.mutate({ command: item.command, enabled: !item.command.enabled })}
                      >
                        {item.command.enabled ? <PowerOffIcon data-icon="inline-start" /> : <PowerIcon data-icon="inline-start" />}
                        {item.command.enabled ? "Pause" : "Enable"}
                      </Button>
                      <Button
                        type="button"
                        size="sm"
                        disabled={!canWrite || busy || !effectiveChannelId || !testUserId.trim()}
                        onClick={() => {
                          selectCommand(item);
                          testCommand.mutate(item.command);
                        }}
                      >
                        <EyeIcon data-icon="inline-start" />
                        Test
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
                <CommandIcon />
              </EmptyMedia>
              <EmptyTitle>No custom commands yet</EmptyTitle>
              <EmptyDescription>Create a command, render it in test mode, then enable it when the proof looks right.</EmptyDescription>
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
            <h3>/{commandName || "hello"}</h3>
          </span>
          <StatusPill state={commandEnabled ? "ready" : "test-mode"}>{commandEnabled ? "Enabled" : "Test mode"}</StatusPill>
        </div>
        <DiscordCommandPreview
          commandName={commandName || "hello"}
          username={testUsername || "Terry"}
          args={testArgs}
          content={commandPreview}
        />
        <StudioLifecyclePreview
          label="Command delivery preview"
          steps={[
            { label: "Slash typed", detail: `/${commandName || "hello"}`, state: "ready" },
            { label: "Alias resolves", detail: aliasName ? `/${aliasName}` : "Optional", state: aliasName ? "ready" : "watch" },
            { label: "Template renders", detail: testArgs || "No args", state: commandPreview.trim() ? "ready" : "watch" },
            { label: "Receipt stored", detail: `${data.deliveries.length} proof(s)`, state: data.deliveries.length > 0 ? "ready" : "watch" },
            { label: "Live enabled", detail: commandEnabled ? "Enabled" : "Test mode", state: commandEnabled ? "ready" : "needs-proof" },
          ]}
        />

        <FieldSet className={styles.sourceForm}>
          <FieldLegend>{activeAlias ? "Edit alias" : "Create alias"}</FieldLegend>
          <FieldGroup className={styles.formGrid}>
            <Field>
              <FieldLabel htmlFor="commands-alias-name">Alias</FieldLabel>
              <Input
                id="commands-alias-name"
                value={aliasName}
                maxLength={32}
                onChange={(event) => setAliasName(normalizeCommandName(event.target.value))}
              />
            </Field>
            <Field>
              <FieldLabel>Target command</FieldLabel>
              <CommandTargetSelect
                commands={data.commandItems.map((item) => item.command)}
                value={effectiveAliasTarget}
                fallback={commandName}
                onValueChange={setAliasTarget}
              />
            </Field>
            <Field>
              <FieldLabel>Status</FieldLabel>
              <ToggleGroup
                type="single"
                variant="outline"
                value={aliasEnabled ? "enabled" : "paused"}
                onValueChange={(value) => {
                  if (value === "enabled" || value === "paused") {
                    setAliasEnabled(value === "enabled");
                  }
                }}
              >
                <ToggleGroupItem value="paused">Test mode</ToggleGroupItem>
                <ToggleGroupItem value="enabled">Enabled</ToggleGroupItem>
              </ToggleGroup>
            </Field>
          </FieldGroup>
          <div className={styles.buttonRow}>
            <Button
              type="button"
              disabled={!canWrite || busy || !aliasName.trim() || !effectiveAliasTarget}
              onClick={() => saveAlias.mutate()}
            >
              {activeAlias ? <SaveIcon data-icon="inline-start" /> : <PlusIcon data-icon="inline-start" />}
              {activeAlias ? "Save alias" : "Create alias"}
            </Button>
            <Button type="button" variant="outline" onClick={newAliasDraft}>
              New alias
            </Button>
          </div>
        </FieldSet>

        {data.aliases.length > 0 ? (
          <Table className={styles.sourceTable}>
            <TableHeader>
              <TableRow>
                <TableHead>Alias</TableHead>
                <TableHead>Target</TableHead>
                <TableHead>Status</TableHead>
                <TableHead>Actions</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {data.aliases.map((alias) => (
                <TableRow data-state={alias.id === selectedAliasId ? "selected" : undefined} key={alias.id}>
                  <TableCell>
                    <button className={styles.textPickButton} type="button" onClick={() => selectAlias(alias)}>
                      <strong>/{alias.alias}</strong>
                      <small>Shortcut for /{alias.target}</small>
                    </button>
                  </TableCell>
                  <TableCell>/{alias.target}</TableCell>
                  <TableCell>
                    <StatusPill state={aliasState(alias)}>{alias.enabled ? "Enabled" : "Test mode"}</StatusPill>
                  </TableCell>
                  <TableCell>
                    <Button
                      type="button"
                      size="sm"
                      variant="outline"
                      disabled={!canWrite || busy}
                      onClick={() => toggleAlias.mutate({ alias, enabled: !alias.enabled })}
                    >
                      {alias.enabled ? <PowerOffIcon data-icon="inline-start" /> : <PowerIcon data-icon="inline-start" />}
                      {alias.enabled ? "Pause" : "Enable"}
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
                <LinkIcon />
              </EmptyMedia>
              <EmptyTitle>No aliases yet</EmptyTitle>
              <EmptyDescription>Create a short alias after the target command exists.</EmptyDescription>
            </EmptyHeader>
          </Empty>
        )}

        <div className={styles.proofNote}>
          <ShieldCheckIcon />
          <p>
            {data.commandsDetail} {data.aliasesDetail}
          </p>
        </div>
      </section>
    </div>
  );
}

export function CommandsPreview({
  overview,
  session,
}: {
  overview: AdminOverview;
  session: AdminSession;
}) {
  const data = useCommandsData(overview.guildId);
  const firstItem = data.commandItems[0] ?? null;
  const preview = firstItem
    ? renderLocalCommandTemplate(
        templateContent(firstItem.version?.template),
        overview.guildId,
        session.user_id ?? "123456789012345678",
        session.username ?? "Terry",
        "rules"
      )
    : renderLocalCommandTemplate(defaultCommandContent, overview.guildId, session.user_id ?? "123456789012345678", session.username ?? "Terry", "rules");

  return (
    <div className={cn(styles.previewPanel, styles.commandsPreviewPanel)}>
      <section className={styles.discordPreviewCard}>
        <div className={styles.panelSubhead}>
          <span>
            <p className="context-label">Commands Preview</p>
            <h3>{firstItem ? `/${firstItem.command.name}` : "/hello"}</h3>
          </span>
          <StatusPill state={firstItem?.command.enabled ? "ready" : "test-mode"}>
            {firstItem?.command.enabled ? "Enabled" : "Test mode"}
          </StatusPill>
        </div>
        <DiscordCommandPreview
          commandName={firstItem?.command.name ?? "hello"}
          username={session.username ?? "Terry"}
          args="rules"
          content={preview}
        />
      </section>

      <section className={styles.livePanel}>
        <div className={styles.panelHead}>
          <div>
            <p className="context-label">Command Registry</p>
            <h3>{data.commandItems.length} command(s)</h3>
          </div>
          <StatusPill state={session.authenticated ? data.commandsState : "needs-proof"}>
            {session.authenticated ? data.commandsLabel : "Login needed"}
          </StatusPill>
        </div>
        <div className={styles.itemList}>
          {data.commandItems.slice(0, 4).map((item) => (
            <article className={styles.itemCard} key={item.command.id}>
              <div>
                <strong>/{item.command.name}</strong>
                <StatusPill state={commandState(item.command)}>
                  {item.command.enabled ? "Enabled" : "Test mode"}
                </StatusPill>
              </div>
              <small>v{item.version?.version ?? item.command.current_version} - {templateContent(item.version?.template)}</small>
            </article>
          ))}
          {data.commandItems.length === 0 ? (
            <div className={styles.emptyCard}>Create the first command from the Studio tab.</div>
          ) : null}
        </div>
      </section>
    </div>
  );
}

export function CommandsProof({
  overview,
  session,
}: {
  overview: AdminOverview;
  session: AdminSession;
}) {
  const data = useCommandsData(overview.guildId);
  const latestDelivery = data.deliveries[0];
  const rows = [
    {
      label: "Admin session",
      detail: session.authenticated ? `${session.username ?? "Discord user"} can manage commands.` : "Discord login is required.",
      state: session.authenticated ? "ready" : "needs-proof",
    },
    {
      label: "Command reads",
      detail: data.commandsDetail,
      state: data.commandsState,
    },
    {
      label: "Alias reads",
      detail: data.aliasesDetail,
      state: data.aliasesState,
    },
    {
      label: "Latest render proof",
      detail: latestDelivery?.id
        ? `${recordStatusLabel(latestDelivery.status)} test mode delivery ${shortId(latestDelivery.id)}.`
        : "Run a command render test to create a delivery receipt.",
      state: latestDelivery ? "ready" : "watch",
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

function CommandStat({ label, value, state }: { label: string; value: string; state: ReadinessState }) {
  return (
    <span className={styles.statCell}>
      <small>{label}</small>
      <b>{value}</b>
      <StatusPill state={state}>{proofLabel(state)}</StatusPill>
    </span>
  );
}

function DiscordCommandPreview({
  commandName,
  username,
  args,
  content,
}: {
  commandName: string;
  username: string;
  args: string;
  content: string;
}) {
  return (
    <div className={styles.discordLivePreview}>
      <div className={styles.previewChrome}>
        <span>#{commandName || "hello"}</span>
        <StatusPill state="test-mode">Preview</StatusPill>
      </div>
      <div className={styles.discordMessagePreview}>
        <span className={styles.discordAvatar}>{username.trim().charAt(0).toUpperCase() || "T"}</span>
        <div>
          <strong>{username || "Terry"}</strong>
          <small>/{commandName || "hello"} {args}</small>
          <p>{content}</p>
        </div>
      </div>
      <dl className={styles.previewMeta}>
        <div>
          <dt>Trigger</dt>
          <dd>/{commandName || "hello"}</dd>
        </div>
        <div>
          <dt>Args</dt>
          <dd>{args || "none"}</dd>
        </div>
      </dl>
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

function CommandTargetSelect({
  commands,
  value,
  fallback,
  onValueChange,
}: {
  commands: CustomCommandRecord[];
  value: string;
  fallback: string;
  onValueChange: (value: string) => void;
}) {
  const options = commands.length > 0 ? commands : [{ id: "draft", name: fallback || "hello" } as CustomCommandRecord];
  const normalizedValue = options.some((command) => command.name === value) ? value : options[0]?.name ?? "";
  return (
    <Select value={normalizedValue} onValueChange={onValueChange} disabled={options.length === 0}>
      <SelectTrigger className={styles.selectTrigger}>
        <SelectValue placeholder="Target command" />
      </SelectTrigger>
      <SelectContent>
        <SelectGroup>
          {options.map((command) => (
            <SelectItem value={command.name} key={command.id}>
              /{command.name}
            </SelectItem>
          ))}
        </SelectGroup>
      </SelectContent>
    </Select>
  );
}

function useCommandsData(guildId: string) {
  const guild = encodeURIComponent(guildId);
  const commandsQuery = useCommandsQuery<CommandsPayload>(`commands/custom?guild_id=${guild}`);
  const aliasesQuery = useCommandsQuery<AliasesPayload>(`commands/aliases?guild_id=${guild}`);
  const channelsQuery = useCommandsQuery<DiscordChannelsPayload>(`discord/guilds/${guild}/channels`);
  const deliveriesQuery = useCommandsQuery<WebhookDeliveriesPayload>(`webhook-deliveries?guild_id=${guild}&module_key=commands&limit=10`);

  const commandItems = useMemo(() => {
    if (!commandsQuery.data?.ok) {
      return [];
    }
    const payload = commandsQuery.data.payload;
    if (payload?.items?.length) {
      return payload.items;
    }
    return (payload?.commands ?? []).map((command) => ({ command, version: null }));
  }, [commandsQuery.data]);

  const aliases = useMemo(
    () => (aliasesQuery.data?.ok ? aliasesQuery.data.payload?.aliases ?? [] : []),
    [aliasesQuery.data]
  );
  const channels = useMemo(
    () => (channelsQuery.data?.ok ? channelsQuery.data.payload?.channels ?? [] : []),
    [channelsQuery.data]
  );
  const deliveries = useMemo(
    () => (deliveriesQuery.data?.ok ? deliveriesQuery.data.payload?.deliveries ?? [] : []),
    [deliveriesQuery.data]
  );
  const channelOptions = useMemo(
    () =>
      channels
        .filter((channel) => channel.bot_can_view && channel.bot_can_send_messages)
        .sort((left, right) => channelLabel(left).localeCompare(channelLabel(right))),
    [channels]
  );

  return {
    commandItems,
    aliases,
    channels,
    channelOptions,
    deliveries,
    isFetching: commandsQuery.isFetching || aliasesQuery.isFetching || channelsQuery.isFetching || deliveriesQuery.isFetching,
    commandsState: stateFromResult(commandsQuery.data, commandsQuery.isFetching),
    aliasesState: stateFromResult(aliasesQuery.data, aliasesQuery.isFetching),
    channelsState: stateFromResult(channelsQuery.data, channelsQuery.isFetching),
    deliveriesState: stateFromResult(deliveriesQuery.data, deliveriesQuery.isFetching),
    commandsLabel: labelFromResult(commandsQuery.data, commandsQuery.isFetching),
    aliasesLabel: labelFromResult(aliasesQuery.data, aliasesQuery.isFetching),
    commandsDetail: commandsQuery.data?.ok
      ? `${commandItems.length} custom command record(s) loaded from Rust.`
      : protectedDetail(commandsQuery.data, "Custom commands have not loaded."),
    aliasesDetail: aliasesQuery.data?.ok
      ? `${aliases.length} alias record(s) loaded from Rust.`
      : protectedDetail(aliasesQuery.data, "Command aliases have not loaded."),
    channelsDetail: channelsQuery.data?.ok
      ? `${channelOptions.length} command test channel(s) are available.`
      : protectedDetail(channelsQuery.data, "Discord channels have not loaded."),
  };
}

function useCommandsQuery<T>(path: string) {
  return useQuery({
    queryKey: ["commands-workbench", path],
    queryFn: () => fetchCommandsApi<T>(path),
    staleTime: 20_000,
    retry: false,
  });
}

async function fetchCommandsApi<T>(path: string): Promise<ApiResult<T>> {
  return requestCommandsApi<T>(path, { method: "GET" });
}

async function requestCommandsApi<T>(path: string, init: RequestInit): Promise<ApiResult<T>> {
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

function commandFromPayload(payload: CommandCreatePayload | CommandPatchPayload | null) {
  return payload?.command ?? null;
}

function versionFromPayload(payload: CommandCreatePayload | CommandPatchPayload | null) {
  return payload?.version ?? null;
}

function aliasFromPayload(payload: AliasPatchPayload | AliasRecord | null) {
  if (!payload) {
    return null;
  }
  if ("alias" in payload && typeof payload.alias === "object") {
    return payload.alias ?? null;
  }
  if ("id" in payload && "target" in payload) {
    return payload as AliasRecord;
  }
  return null;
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
    return "Discord owner session is required.";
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
    return "Test mode";
  }
  return "Watch";
}

function commandState(command: CustomCommandRecord): ReadinessState {
  return command.enabled ? "ready" : "test-mode";
}

function aliasState(alias: AliasRecord): ReadinessState {
  return alias.enabled ? "ready" : "test-mode";
}

function templateContent(template: CustomCommandTemplate | undefined | null) {
  return template?.content?.trim() || defaultCommandContent;
}

function normalizeCommandName(value: string) {
  return value
    .toLowerCase()
    .replace(/[^a-z0-9_-]/g, "")
    .slice(0, 32);
}

function renderLocalCommandTemplate(template: string, guildId: string, userId: string, username: string, args: string) {
  const safeUserId = userId.trim() || "123456789012345678";
  const safeUsername = username.trim() || "member";
  return template
    .replaceAll("{guild_id}", guildId)
    .replaceAll("{user_id}", safeUserId)
    .replaceAll("{username}", safeUsername)
    .replaceAll("{mention}", `<@${safeUserId}>`)
    .replaceAll("{args}", args);
}

function preferredCommandChannelId(channels: DiscordChannelRecord[]) {
  return (
    channels.find((channel) => channel.name?.toLowerCase().includes("bot"))?.channel_id ??
    channels.find((channel) => channel.name?.toLowerCase().includes("command"))?.channel_id ??
    channels.find((channel) => channel.name?.toLowerCase().includes("general"))?.channel_id ??
    channels[0]?.channel_id ??
    ""
  );
}

function safeChannelId(value: string, channels: DiscordChannelRecord[], fallback: string) {
  if (channels.some((channel) => channel.channel_id === value)) {
    return value;
  }
  return fallback;
}

function channelLabel(channel: DiscordChannelRecord) {
  const name = channel.name?.trim() || channel.channel_id;
  return `#${name}${channel.bot_can_manage_webhooks ? "" : " · no webhooks"}`;
}

function shortId(value: string) {
  return value.length > 12 ? `${value.slice(0, 8)}...${value.slice(-4)}` : value;
}
