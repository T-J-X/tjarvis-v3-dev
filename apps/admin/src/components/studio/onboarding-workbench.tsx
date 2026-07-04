"use client";

import { useMemo, useState } from "react";
import {
  AlertTriangleIcon,
  CheckCircle2Icon,
  EyeIcon,
  GiftIcon,
  PlusIcon,
  PowerIcon,
  PowerOffIcon,
  SaveIcon,
  ShieldCheckIcon,
  UserPlusIcon,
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
import { StudioWorkflowStrip } from "@/components/studio/studio-workflow";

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

type DiscordRoleRecord = {
  role_id: string;
  name: string | null;
  position: number | null;
  is_deleted: boolean;
};

type OnboardingTemplate = {
  content?: string;
  alias?: string;
  username?: string;
  avatar_url?: string;
};

type OnboardingRuleRecord = {
  id: string;
  guild_id: string;
  channel_id: string;
  enabled: boolean;
  template: OnboardingTemplate;
  created_at: string;
  updated_at: string;
};

type AutoroleRuleRecord = {
  id: string;
  guild_id: string;
  role_id: string;
  enabled: boolean;
  config: Record<string, unknown>;
  created_at: string;
  updated_at: string;
};

type AutoroleAssignmentRecord = {
  id: string;
  autorole_rule_id?: string | null;
  guild_id: string;
  user_id: string;
  role_id: string;
  status: string;
  dry_run: boolean;
  job_id?: string | null;
  error?: string | null;
  created_at: string;
};

type DeliveryRecord = {
  id?: string;
  channel_id?: string | null;
  status?: string;
  dry_run?: boolean;
  created_at?: string;
};

type RuleKind = "welcome" | "goodbye";

type RulesPayload = {
  rules?: OnboardingRuleRecord[];
};

type AutoroleRulesPayload = {
  rules?: AutoroleRuleRecord[];
};

type AutoroleAssignmentsPayload = {
  assignments?: AutoroleAssignmentRecord[];
};

type DiscordChannelsPayload = {
  channels?: DiscordChannelRecord[];
};

type DiscordRolesPayload = {
  roles?: DiscordRoleRecord[];
};

type DeliveriesPayload = {
  deliveries?: DeliveryRecord[];
};

type OnboardingPreviewPayload = {
  rule_id?: string;
  delivery_id?: string;
  dry_run?: boolean;
  preview?: { content?: string };
};

type AutoroleTestPayload = {
  assignment?: AutoroleAssignmentRecord;
  job?: { id?: string };
};

type ActionNotice = {
  state: ReadinessState;
  title: string;
  detail: string;
};

const defaultWelcomeContent = "Welcome {mention} to {guild_id}, {username}. Start in #rules and say hello.";
const defaultGoodbyeContent = "{username} left the server. Thanks for spending time with us.";

export function OnboardingWorkbench({
  overview,
  session,
}: {
  overview: AdminOverview;
  session: AdminSession;
}) {
  const queryClient = useQueryClient();
  const data = useOnboardingData(overview.guildId);
  const canWrite = session.authenticated;
  const [ruleKind, setRuleKind] = useState<RuleKind>("welcome");
  const [selectedRuleId, setSelectedRuleId] = useState("");
  const [channelId, setChannelId] = useState("");
  const [content, setContent] = useState(defaultWelcomeContent);
  const [alias, setAlias] = useState("TJARVIS Arrivals");
  const [avatarUrl, setAvatarUrl] = useState("");
  const [testUserId, setTestUserId] = useState(session.user_id ?? "123456789012345678");
  const [testUsername, setTestUsername] = useState(session.username ?? "Terry");
  const [selectedRoleId, setSelectedRoleId] = useState("");
  const [previewContent, setPreviewContent] = useState("");
  const [notice, setNotice] = useState<ActionNotice | null>(null);

  const preferredChannelId = preferredOnboardingChannelId(data.channelOptions);
  const effectiveChannelId = safeChannelId(channelId, data.channelOptions, preferredChannelId);
  const activeRule = selectedRuleId
    ? [...data.welcomeRules, ...data.goodbyeRules].find((rule) => rule.id === selectedRuleId) ?? null
    : null;
  const localPreview = previewContent || renderLocalTemplate(content, overview.guildId, testUserId, testUsername);
  const effectiveRoleId = safeRoleId(selectedRoleId, data.roleOptions, data.roleOptions[0]?.role_id ?? "");

  function actorPayload() {
    return session.user_id ? { actor_user_id: session.user_id } : {};
  }

  async function refreshOnboarding() {
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: ["onboarding-workbench"] }),
      queryClient.invalidateQueries({ queryKey: ["admin-overview"] }),
    ]);
  }

  function selectRule(kind: RuleKind, rule: OnboardingRuleRecord) {
    setRuleKind(kind);
    setSelectedRuleId(rule.id);
    setChannelId(rule.channel_id);
    setContent(templateContent(rule.template, kind));
    setAlias(rule.template.alias ?? rule.template.username ?? defaultAlias(kind));
    setAvatarUrl(rule.template.avatar_url ?? "");
    setPreviewContent("");
  }

  function newRule(kind: RuleKind) {
    setRuleKind(kind);
    setSelectedRuleId("");
    setChannelId(preferredChannelId);
    setContent(kind === "welcome" ? defaultWelcomeContent : defaultGoodbyeContent);
    setAlias(defaultAlias(kind));
    setAvatarUrl("");
    setPreviewContent("");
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

  const saveRule = useMutation({
    mutationFn: () => {
      const endpoint = onboardingRuleEndpoint(ruleKind, activeRule?.id);
      const method = activeRule ? "PATCH" : "POST";
      return requestOnboardingApi<OnboardingRuleRecord>(endpoint, {
        method,
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          guild_id: overview.guildId,
          channel_id: effectiveChannelId,
          template: {
            content,
            alias: alias.trim() || defaultAlias(ruleKind),
            username: alias.trim() || defaultAlias(ruleKind),
            avatar_url: avatarUrl.trim() || undefined,
          },
          enabled: activeRule?.enabled,
          ...actorPayload(),
        }),
      });
    },
    onSuccess: async (result) => {
      report(activeRule ? "Rule saved" : "Rule created", result, (payload) => {
        if (payload?.id) {
          setSelectedRuleId(payload.id);
        }
        return payload
          ? `${ruleLabel(ruleKind)} rule targets ${shortChannel(payload.channel_id)} and is ${payload.enabled ? "enabled" : "in test mode"}.`
          : "Rust stored the rule.";
      });
      if (result.ok) {
        await refreshOnboarding();
      }
    },
  });

  const toggleRule = useMutation({
    mutationFn: ({ kind, rule, enabled }: { kind: RuleKind; rule: OnboardingRuleRecord; enabled: boolean }) =>
      requestOnboardingApi<OnboardingRuleRecord>(onboardingRuleEndpoint(kind, rule.id), {
        method: "PATCH",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          enabled,
          ...actorPayload(),
        }),
      }),
    onSuccess: async (result) => {
      report("Rule status updated", result, (payload) =>
        payload ? `${shortChannel(payload.channel_id)} is now ${payload.enabled ? "enabled" : "paused"}.` : "Rust updated the rule."
      );
      if (result.ok) {
        await refreshOnboarding();
      }
    },
  });

  const testRule = useMutation({
    mutationFn: ({ kind, rule }: { kind: RuleKind; rule: OnboardingRuleRecord }) =>
      requestOnboardingApi<OnboardingPreviewPayload>(`${onboardingRuleEndpoint(kind, rule.id)}/test`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          user_id: testUserId.trim(),
          username: testUsername.trim() || undefined,
          ...actorPayload(),
        }),
      }),
    onSuccess: async (result) => {
      report("Test mode preview recorded", result, (payload) => {
        if (payload?.preview?.content) {
          setPreviewContent(payload.preview.content);
        }
        return payload?.delivery_id
          ? `Rust recorded onboarding delivery ${payload.delivery_id}.`
          : "Rust rendered the onboarding preview.";
      });
      if (result.ok) {
        await refreshOnboarding();
      }
    },
  });

  const createAutorole = useMutation({
    mutationFn: () =>
      requestOnboardingApi<AutoroleRuleRecord>("onboarding/autorole-rules", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          guild_id: overview.guildId,
          role_id: effectiveRoleId,
          config: { source: "welcome-studio" },
          ...actorPayload(),
        }),
      }),
    onSuccess: async (result) => {
      report("Autorole rule created", result, (payload) =>
        payload ? `Rust created an autorole rule for ${roleLabelById(data.roles, payload.role_id)}.` : "Rust created the autorole rule."
      );
      if (result.ok) {
        await refreshOnboarding();
      }
    },
  });

  const toggleAutorole = useMutation({
    mutationFn: ({ rule, enabled }: { rule: AutoroleRuleRecord; enabled: boolean }) =>
      requestOnboardingApi<AutoroleRuleRecord>(`onboarding/autorole-rules/${encodeURIComponent(rule.id)}`, {
        method: "PATCH",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          enabled,
          ...actorPayload(),
        }),
      }),
    onSuccess: async (result) => {
      report("Autorole status updated", result, (payload) =>
        payload ? `${roleLabelById(data.roles, payload.role_id)} is ${payload.enabled ? "enabled" : "paused"}.` : "Rust updated autorole."
      );
      if (result.ok) {
        await refreshOnboarding();
      }
    },
  });

  const testAutorole = useMutation({
    mutationFn: (rule: AutoroleRuleRecord) =>
      requestOnboardingApi<AutoroleTestPayload>(`onboarding/autorole-rules/${encodeURIComponent(rule.id)}/test`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          user_id: testUserId.trim(),
          username: testUsername.trim() || undefined,
          ...actorPayload(),
        }),
      }),
    onSuccess: async (result) => {
      report("Autorole test mode queued", result, (payload) =>
        payload?.job?.id ? `Rust queued test mode autorole job ${payload.job.id}.` : "Rust queued the autorole test mode."
      );
      if (result.ok) {
        await refreshOnboarding();
      }
    },
  });

  const busy =
    data.isFetching ||
    saveRule.isPending ||
    toggleRule.isPending ||
    testRule.isPending ||
    createAutorole.isPending ||
    toggleAutorole.isPending ||
    testAutorole.isPending;

  return (
    <div className={cn(styles.workbench, styles.onboardingWorkbench)} data-testid="onboarding-workbench">
      <section className={styles.livePanel}>
        <div className={styles.panelHead}>
          <div>
            <p className="context-label">Welcome Studio</p>
            <h3>Arrivals, departures, and autoroles</h3>
          </div>
          <StatusPill state={data.welcomeState}>{data.welcomeLabel}</StatusPill>
        </div>

        <div className={styles.statGrid}>
          <OnboardingStat label="Welcome" value={String(data.welcomeRules.length)} state={data.welcomeState} />
          <OnboardingStat label="Goodbye" value={String(data.goodbyeRules.length)} state={data.goodbyeState} />
          <OnboardingStat label="Autoroles" value={String(data.autoroleRules.length)} state={data.autoroleState} />
        </div>

        <StudioWorkflowStrip
          label="Welcome workflow"
          steps={[
            { label: "Message", detail: ruleKind === "welcome" ? "Arrival copy" : "Departure copy", state: data.welcomeState },
            { label: "Channel", detail: effectiveChannelId ? shortChannel(effectiveChannelId) : "Pick target", state: effectiveChannelId ? "ready" : "needs-proof" },
            { label: "Role", detail: effectiveRoleId ? roleLabelById(data.roles, effectiveRoleId) : "Optional autorole", state: effectiveRoleId ? data.autoroleState : "watch" },
            { label: "Test user", detail: testUsername || "Test member", state: testUserId.trim() ? "ready" : "needs-proof" },
            { label: "Proof", detail: overview.writeMode === "live" ? "Confirm before live" : "Safe test mode", state: overview.writeMode === "live" ? "needs-proof" : "test-mode" },
          ]}
        />

        <FieldSet className={styles.sourceForm}>
          <FieldLegend>{activeRule ? "Edit rule" : "Create rule"}</FieldLegend>
          <FieldDescription>
            Welcome and goodbye messages are saved in Rust, previewed through the webhook test mode ledger, and gated before live use.
          </FieldDescription>
          <FieldGroup className={styles.formGrid}>
            <Field>
              <FieldLabel>Rule type</FieldLabel>
              <ToggleGroup
                type="single"
                variant="outline"
                value={ruleKind}
                onValueChange={(value) => {
                  if (value === "welcome" || value === "goodbye") {
                    newRule(value);
                  }
                }}
              >
                <ToggleGroupItem value="welcome">Welcome</ToggleGroupItem>
                <ToggleGroupItem value="goodbye">Goodbye</ToggleGroupItem>
              </ToggleGroup>
            </Field>
            <Field>
              <FieldLabel>Target channel</FieldLabel>
              <ChannelSelect channels={data.channelOptions} value={effectiveChannelId} onValueChange={setChannelId} />
            </Field>
            <Field>
              <FieldLabel htmlFor="onboarding-alias">Posting alias</FieldLabel>
              <Input id="onboarding-alias" value={alias} onChange={(event) => setAlias(event.target.value)} />
            </Field>
            <Field>
              <FieldLabel htmlFor="onboarding-avatar">Avatar URL</FieldLabel>
              <Input id="onboarding-avatar" value={avatarUrl} onChange={(event) => setAvatarUrl(event.target.value)} />
            </Field>
            <Field className={styles.fullSpan}>
              <FieldLabel htmlFor="onboarding-content">Message template</FieldLabel>
              <Textarea
                id="onboarding-content"
                className={styles.payloadEditor}
                value={content}
                onChange={(event) => {
                  setContent(event.target.value);
                  setPreviewContent("");
                }}
              />
              <FieldDescription>
                Supported placeholders: {"{mention}"}, {"{username}"}, {"{user_id}"}, {"{guild_id}"}.
              </FieldDescription>
            </Field>
            <Field>
              <FieldLabel htmlFor="onboarding-test-user">Test user id</FieldLabel>
              <Input id="onboarding-test-user" value={testUserId} onChange={(event) => setTestUserId(event.target.value)} />
            </Field>
            <Field>
              <FieldLabel htmlFor="onboarding-test-name">Test username</FieldLabel>
              <Input id="onboarding-test-name" value={testUsername} onChange={(event) => setTestUsername(event.target.value)} />
            </Field>
          </FieldGroup>
          <div className={styles.buttonRow}>
            <Button type="button" disabled={!canWrite || busy || !effectiveChannelId || !content.trim()} onClick={() => saveRule.mutate()}>
              {activeRule ? <SaveIcon data-icon="inline-start" /> : <PlusIcon data-icon="inline-start" />}
              {activeRule ? "Save rule" : "Create rule"}
            </Button>
            <Button type="button" variant="outline" onClick={() => newRule(ruleKind)}>
              New draft
            </Button>
            <Button
              type="button"
              variant="outline"
              disabled={!canWrite || busy || !activeRule || !testUserId.trim()}
              onClick={() => activeRule && testRule.mutate({ kind: ruleKind, rule: activeRule })}
            >
              <EyeIcon data-icon="inline-start" />
              Test mode test
            </Button>
          </div>
        </FieldSet>

        <RuleTable
          kind="welcome"
          rules={data.welcomeRules}
          channels={data.channels}
          selectedId={selectedRuleId}
          busy={busy}
          canWrite={canWrite}
          onSelect={selectRule}
          onToggle={(rule, enabled) => toggleRule.mutate({ kind: "welcome", rule, enabled })}
          onTest={(rule) => testRule.mutate({ kind: "welcome", rule })}
        />
        <RuleTable
          kind="goodbye"
          rules={data.goodbyeRules}
          channels={data.channels}
          selectedId={selectedRuleId}
          busy={busy}
          canWrite={canWrite}
          onSelect={selectRule}
          onToggle={(rule, enabled) => toggleRule.mutate({ kind: "goodbye", rule, enabled })}
          onTest={(rule) => testRule.mutate({ kind: "goodbye", rule })}
        />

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
            <h3>{ruleKind === "welcome" ? "Arrival message" : "Departure message"}</h3>
          </span>
          <StatusPill state={overview.writeMode === "live" ? "ready" : "test-mode"}>
            {overview.writeMode === "live" ? "Live armed" : "Test mode"}
          </StatusPill>
        </div>
        <DiscordOnboardingPreview alias={alias || defaultAlias(ruleKind)} content={localPreview} />

        <FieldSet className={styles.sourceForm}>
          <FieldLegend>Autorole</FieldLegend>
          <FieldDescription>
            Autorole tests queue a Rust test mode assignment so role mutation proof is visible before live use.
          </FieldDescription>
          <FieldGroup className={styles.formGrid}>
            <Field className={styles.fullSpan}>
              <FieldLabel>Role</FieldLabel>
              <RoleSelect roles={data.roleOptions} value={effectiveRoleId} onValueChange={setSelectedRoleId} />
            </Field>
          </FieldGroup>
          <div className={styles.buttonRow}>
            <Button type="button" disabled={!canWrite || busy || !effectiveRoleId} onClick={() => createAutorole.mutate()}>
              <UserPlusIcon data-icon="inline-start" />
              Create autorole
            </Button>
          </div>
        </FieldSet>

        {data.autoroleRules.length > 0 ? (
          <Table className={styles.sourceTable}>
            <TableHeader>
              <TableRow>
                <TableHead>Role</TableHead>
                <TableHead>Status</TableHead>
                <TableHead>Actions</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {data.autoroleRules.map((rule) => (
                <TableRow key={rule.id}>
                  <TableCell>{roleLabelById(data.roles, rule.role_id)}</TableCell>
                  <TableCell>
                    <StatusPill state={rule.enabled ? "ready" : "test-mode"}>{rule.enabled ? "Enabled" : "Paused"}</StatusPill>
                  </TableCell>
                  <TableCell>
                    <div className={styles.actionButtons}>
                      <Button
                        type="button"
                        size="sm"
                        variant="outline"
                        disabled={!canWrite || busy}
                        onClick={() => toggleAutorole.mutate({ rule, enabled: !rule.enabled })}
                      >
                        {rule.enabled ? <PowerOffIcon data-icon="inline-start" /> : <PowerIcon data-icon="inline-start" />}
                        {rule.enabled ? "Pause" : "Enable"}
                      </Button>
                      <Button type="button" size="sm" disabled={!canWrite || busy || !testUserId.trim()} onClick={() => testAutorole.mutate(rule)}>
                        <ShieldCheckIcon data-icon="inline-start" />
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
                <GiftIcon />
              </EmptyMedia>
              <EmptyTitle>No autoroles yet</EmptyTitle>
              <EmptyDescription>Create a test mode autorole rule before enabling member mutation.</EmptyDescription>
            </EmptyHeader>
          </Empty>
        )}
      </section>
    </div>
  );
}

export function OnboardingPreview({
  overview,
  session,
}: {
  overview: AdminOverview;
  session: AdminSession;
}) {
  const data = useOnboardingData(overview.guildId);
  const firstRule = data.welcomeRules[0] ?? data.goodbyeRules[0] ?? null;
  const content = firstRule
    ? renderLocalTemplate(templateContent(firstRule.template, "welcome"), overview.guildId, session.user_id ?? "123456789012345678", session.username ?? "member")
    : renderLocalTemplate(defaultWelcomeContent, overview.guildId, session.user_id ?? "123456789012345678", session.username ?? "member");

  return (
    <div className={cn(styles.previewPanel, styles.onboardingPreviewPanel)}>
      <section className={styles.discordPreviewCard}>
        <div className={styles.panelSubhead}>
          <span>
            <p className="context-label">Welcome Preview</p>
            <h3>{firstRule ? channelLabelById(data.channels, firstRule.channel_id) : "Draft arrival"}</h3>
          </span>
          <StatusPill state={firstRule?.enabled ? "ready" : "test-mode"}>{firstRule?.enabled ? "Enabled" : "Test mode"}</StatusPill>
        </div>
        <DiscordOnboardingPreview alias={firstRule?.template.alias ?? "TJARVIS Arrivals"} content={content} />
      </section>
      <section className={styles.livePanel}>
        <div className={styles.panelHead}>
          <div>
            <p className="context-label">Rule Registry</p>
            <h3>{data.welcomeRules.length + data.goodbyeRules.length} message rule(s)</h3>
          </div>
          <StatusPill state={session.authenticated ? data.welcomeState : "needs-proof"}>
            {session.authenticated ? data.welcomeLabel : "Login needed"}
          </StatusPill>
        </div>
        <div className={styles.itemList}>
          {[...data.welcomeRules, ...data.goodbyeRules].slice(0, 4).map((rule) => (
            <article className={styles.itemCard} key={rule.id}>
              <div>
                <strong>{templateContent(rule.template, "welcome").slice(0, 48)}</strong>
                <StatusPill state={rule.enabled ? "ready" : "test-mode"}>{rule.enabled ? "Enabled" : "Paused"}</StatusPill>
              </div>
              <small>{channelLabelById(data.channels, rule.channel_id)}</small>
            </article>
          ))}
        </div>
      </section>
    </div>
  );
}

export function OnboardingProof({
  overview,
  session,
}: {
  overview: AdminOverview;
  session: AdminSession;
}) {
  const data = useOnboardingData(overview.guildId);
  const latestAssignment = data.assignments[0];
  const latestDelivery = data.deliveries[0];
  const rows = [
    {
      label: "Admin session",
      detail: session.authenticated ? `${session.username ?? "Discord user"} can manage welcome rules.` : "Discord login is required.",
      state: session.authenticated ? "ready" : "needs-proof",
    },
    {
      label: "Message rules",
      detail: `${data.welcomeRules.length} welcome and ${data.goodbyeRules.length} goodbye rule(s) are visible from Rust.`,
      state: data.welcomeState === "ready" && data.goodbyeState === "ready" ? "ready" : "watch",
    },
    {
      label: "Autorole test mode",
      detail: latestAssignment
        ? `${recordStatusLabel(latestAssignment.status)} for ${roleLabelById(data.roles, latestAssignment.role_id)}.`
        : "No autorole assignment test mode is visible yet.",
      state: latestAssignment ? "test-mode" : "watch",
    },
    {
      label: "Webhook receipt",
      detail: latestDelivery
        ? `${recordStatusLabel(latestDelivery.status)} delivery for ${shortChannel(latestDelivery.channel_id)}.`
        : "Run a welcome or goodbye test mode to record a webhook receipt.",
      state: latestDelivery ? "test-mode" : "watch",
    },
  ] as const;

  return (
    <div className={styles.proofGrid}>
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

function RuleTable({
  kind,
  rules,
  channels,
  selectedId,
  busy,
  canWrite,
  onSelect,
  onToggle,
  onTest,
}: {
  kind: RuleKind;
  rules: OnboardingRuleRecord[];
  channels: DiscordChannelRecord[];
  selectedId: string;
  busy: boolean;
  canWrite: boolean;
  onSelect: (kind: RuleKind, rule: OnboardingRuleRecord) => void;
  onToggle: (rule: OnboardingRuleRecord, enabled: boolean) => void;
  onTest: (rule: OnboardingRuleRecord) => void;
}) {
  if (rules.length === 0) {
    return null;
  }

  return (
    <Table className={styles.sourceTable}>
      <TableHeader>
        <TableRow>
          <TableHead>{ruleLabel(kind)} rule</TableHead>
          <TableHead>Channel</TableHead>
          <TableHead>Status</TableHead>
          <TableHead>Actions</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        {rules.map((rule) => (
          <TableRow data-state={selectedId === rule.id ? "selected" : undefined} key={rule.id}>
            <TableCell>
              <button className={styles.textPickButton} type="button" onClick={() => onSelect(kind, rule)}>
                <strong>{templateContent(rule.template, kind)}</strong>
                <small>{rule.id}</small>
              </button>
            </TableCell>
            <TableCell>{channelLabelById(channels, rule.channel_id)}</TableCell>
            <TableCell>
              <StatusPill state={rule.enabled ? "ready" : "test-mode"}>{rule.enabled ? "Enabled" : "Paused"}</StatusPill>
            </TableCell>
            <TableCell>
              <div className={styles.actionButtons}>
                <Button type="button" size="sm" variant="outline" disabled={!canWrite || busy} onClick={() => onToggle(rule, !rule.enabled)}>
                  {rule.enabled ? <PowerOffIcon data-icon="inline-start" /> : <PowerIcon data-icon="inline-start" />}
                  {rule.enabled ? "Pause" : "Enable"}
                </Button>
                <Button type="button" size="sm" disabled={!canWrite || busy} onClick={() => onTest(rule)}>
                  <EyeIcon data-icon="inline-start" />
                  Test
                </Button>
              </div>
            </TableCell>
          </TableRow>
        ))}
      </TableBody>
    </Table>
  );
}

function OnboardingStat({ label, value, state }: { label: string; value: string; state: ReadinessState }) {
  return (
    <span className={styles.statCell}>
      <small>{label}</small>
      <b>{value}</b>
      <StatusPill state={state}>{proofLabel(state)}</StatusPill>
    </span>
  );
}

function DiscordOnboardingPreview({ alias, content }: { alias: string; content: string }) {
  return (
    <div className={styles.discordMessagePreview}>
      <span className={styles.discordAvatar}>{alias.trim().charAt(0).toUpperCase() || "T"}</span>
      <div>
        <strong>{alias || "TJARVIS Arrivals"}</strong>
        <small>BOT</small>
        <p>{content}</p>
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
        <SelectValue placeholder={channels.length > 0 ? "Select channel" : "No cached channels"} />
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
        <SelectValue placeholder={roles.length > 0 ? "Select role" : "No cached roles"} />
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

function useOnboardingData(guildId: string) {
  const guild = encodeURIComponent(guildId);
  const welcomeQuery = useOnboardingQuery<RulesPayload>(`onboarding/welcome-rules?guild_id=${guild}`);
  const goodbyeQuery = useOnboardingQuery<RulesPayload>(`onboarding/goodbye-rules?guild_id=${guild}`);
  const autoroleQuery = useOnboardingQuery<AutoroleRulesPayload>(`onboarding/autorole-rules?guild_id=${guild}`);
  const assignmentsQuery = useOnboardingQuery<AutoroleAssignmentsPayload>(`onboarding/autorole-assignments?guild_id=${guild}&limit=10`);
  const channelsQuery = useOnboardingQuery<DiscordChannelsPayload>(`discord/guilds/${guild}/channels`);
  const rolesQuery = useOnboardingQuery<DiscordRolesPayload>(`discord/guilds/${guild}/roles`);
  const deliveriesQuery = useOnboardingQuery<DeliveriesPayload>(`webhook-deliveries?guild_id=${guild}&limit=10`);

  const welcomeRules = useMemo(
    () => (welcomeQuery.data?.ok ? welcomeQuery.data.payload?.rules ?? [] : []),
    [welcomeQuery.data]
  );
  const goodbyeRules = useMemo(
    () => (goodbyeQuery.data?.ok ? goodbyeQuery.data.payload?.rules ?? [] : []),
    [goodbyeQuery.data]
  );
  const autoroleRules = useMemo(
    () => (autoroleQuery.data?.ok ? autoroleQuery.data.payload?.rules ?? [] : []),
    [autoroleQuery.data]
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
  const roleOptions = useMemo(
    () =>
      roles
        .filter((role) => !role.is_deleted && role.name !== "@everyone")
        .sort((left, right) => (right.position ?? 0) - (left.position ?? 0)),
    [roles]
  );

  return {
    welcomeRules,
    goodbyeRules,
    autoroleRules,
    assignments,
    channels,
    roles,
    deliveries,
    channelOptions,
    roleOptions,
    isFetching:
      welcomeQuery.isFetching ||
      goodbyeQuery.isFetching ||
      autoroleQuery.isFetching ||
      assignmentsQuery.isFetching ||
      channelsQuery.isFetching ||
      rolesQuery.isFetching ||
      deliveriesQuery.isFetching,
    welcomeState: stateFromResult(welcomeQuery.data, welcomeQuery.isFetching),
    goodbyeState: stateFromResult(goodbyeQuery.data, goodbyeQuery.isFetching),
    autoroleState: stateFromResult(autoroleQuery.data, autoroleQuery.isFetching),
    welcomeLabel: labelFromResult(welcomeQuery.data, welcomeQuery.isFetching),
  };
}

function useOnboardingQuery<T>(path: string) {
  return useQuery({
    queryKey: ["onboarding-workbench", path],
    queryFn: () => fetchOnboardingApi<T>(path),
    staleTime: 20_000,
    retry: false,
  });
}

async function fetchOnboardingApi<T>(path: string): Promise<ApiResult<T>> {
  return requestOnboardingApi<T>(path, { method: "GET" });
}

async function requestOnboardingApi<T>(path: string, init: RequestInit): Promise<ApiResult<T>> {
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

function onboardingRuleEndpoint(kind: RuleKind, id?: string) {
  const base = kind === "welcome" ? "onboarding/welcome-rules" : "onboarding/goodbye-rules";
  return id ? `${base}/${encodeURIComponent(id)}` : base;
}

function defaultAlias(kind: RuleKind) {
  return kind === "welcome" ? "TJARVIS Arrivals" : "TJARVIS Departures";
}

function ruleLabel(kind: RuleKind) {
  return kind === "welcome" ? "Welcome" : "Goodbye";
}

function templateContent(template: OnboardingTemplate | undefined, kind: RuleKind) {
  const fallback = kind === "welcome" ? defaultWelcomeContent : defaultGoodbyeContent;
  return template?.content?.trim() || fallback;
}

function renderLocalTemplate(template: string, guildId: string, userId: string, username: string) {
  const safeUserId = userId.trim() || "123456789012345678";
  return template
    .replaceAll("{guild_id}", guildId)
    .replaceAll("{user_id}", safeUserId)
    .replaceAll("{username}", username.trim() || "member")
    .replaceAll("{mention}", `<@${safeUserId}>`);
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
  if (state === "test-mode") {
    return "Test mode";
  }
  return "Watch";
}

function preferredOnboardingChannelId(channels: DiscordChannelRecord[]) {
  return (
    channels.find((channel) => /welcome|hello|start|rules|general/i.test(channel.name ?? ""))?.channel_id ??
    channels[0]?.channel_id ??
    ""
  );
}

function safeChannelId(chosen: string, channels: DiscordChannelRecord[], fallback: string) {
  if (chosen && channels.some((channel) => channel.channel_id === chosen)) {
    return chosen;
  }
  return fallback;
}

function safeRoleId(chosen: string, roles: DiscordRoleRecord[], fallback: string) {
  if (chosen && roles.some((role) => role.role_id === chosen)) {
    return chosen;
  }
  return fallback;
}

function channelLabel(channel: DiscordChannelRecord) {
  const ready = channel.bot_can_manage_webhooks ? "webhooks" : "no webhooks";
  return `#${channel.name ?? channel.channel_id} · ${ready}`;
}

function channelLabelById(channels: DiscordChannelRecord[], channelId?: string | null) {
  if (!channelId) {
    return "No channel";
  }
  const channel = channels.find((item) => item.channel_id === channelId);
  return channel ? `#${channel.name ?? channel.channel_id}` : shortChannel(channelId);
}

function roleLabel(role: DiscordRoleRecord) {
  return `${role.name ?? role.role_id} · ${role.role_id}`;
}

function roleLabelById(roles: DiscordRoleRecord[], roleId?: string | null) {
  if (!roleId) {
    return "No role";
  }
  const role = roles.find((item) => item.role_id === roleId);
  return role ? role.name ?? role.role_id : roleId;
}

function shortChannel(channelId?: string | null) {
  if (!channelId) {
    return "channel";
  }
  return channelId.length > 9 ? `#${channelId.slice(-6)}` : `#${channelId}`;
}
