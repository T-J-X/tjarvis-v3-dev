"use client";

import { useMemo, useState } from "react";
import { AlertTriangleIcon, LockKeyholeIcon, RadioTowerIcon } from "lucide-react";
import { useQuery } from "@tanstack/react-query";

import { Textarea } from "@/components/ui/textarea";
import type { AdminOverview } from "@/lib/admin-types";
import { cn } from "@/lib/utils";
import { StatusIcon, StatusPill, type ReadinessState } from "@/components/shared/status";

import styles from "./studio-workbench.module.css";

type ApiResult<T> = {
  ok: boolean;
  status: number;
  payload: T | null;
  error?: string;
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
  routes?: unknown[];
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

export function TranslationMeshWorkbench({ overview }: { overview: AdminOverview }) {
  const mesh = useTranslationMeshData(overview.guildId);
  const languageOptions = mesh.languageOptions;
  const [sourceLanguage, setSourceLanguage] = useState("en");
  const [targetLanguage, setTargetLanguage] = useState("fr");

  const safeSource = languageOptions.includes(sourceLanguage) ? sourceLanguage : languageOptions[0] ?? "en";
  const safeTarget = languageOptions.includes(targetLanguage)
    ? targetLanguage
    : languageOptions.find((language) => language !== safeSource) ?? languageOptions[0] ?? "fr";

  return (
    <div className={cn(styles.workbench, styles.translationWorkbench)} data-testid="translation-workbench">
      <section className={styles.livePanel}>
        <div className={styles.panelHead}>
          <div>
            <p className="context-label">Live Rust Mesh</p>
            <h3>Current channel graph</h3>
          </div>
          <StatusPill state={mesh.groupsState}>{mesh.groupsStatusLabel}</StatusPill>
        </div>
        <div className={styles.statGrid}>
          <TranslationStat label="Mesh groups" value={String(mesh.groups.length)} state={mesh.groupsState} />
          <TranslationStat label="Languages" value={String(mesh.languageOptions.length)} state="ready" />
          <TranslationStat label="Single routes" value={String(mesh.routes.length)} state={mesh.routesState} />
        </div>
        <div className={styles.itemList}>
          {mesh.groups.length > 0 ? (
            mesh.groups.map((item) => (
              <article className={styles.itemCard} key={item.group.id}>
                <div>
                  <strong>{item.group.name}</strong>
                  <StatusPill state={item.group.enabled ? "ready" : "watch"}>
                    {item.group.enabled ? "Enabled" : "Disabled"}
                  </StatusPill>
                </div>
                <div className={styles.channelRow}>
                  {item.channels.map((channel) => (
                    <span key={`${item.group.id}-${channel.channel_id}`}>
                      <b>{channel.language.toUpperCase()}</b>
                      <small>{shortChannel(channel.channel_id)}</small>
                    </span>
                  ))}
                </div>
              </article>
            ))
          ) : (
            <article className={styles.emptyCard}>
              <AlertTriangleIcon />
              <span>No mesh groups are visible from the Rust API.</span>
            </article>
          )}
        </div>
      </section>

      <section className={styles.livePanel}>
        <div className={styles.panelHead}>
          <div>
            <p className="context-label">Configure Preview</p>
            <h3>Plan the next dry-run test</h3>
          </div>
          <StatusPill state="dry-run">Local only</StatusPill>
        </div>
        <div className={styles.configGrid}>
          <label>
            <span>Source language</span>
            <select
              className={styles.select}
              data-testid="translation-source-language"
              value={safeSource}
              onChange={(event) => setSourceLanguage(event.target.value)}
            >
              {languageOptions.map((language) => (
                <option key={language} value={language}>
                  {language.toUpperCase()}
                </option>
              ))}
            </select>
          </label>
          <label>
            <span>Target language</span>
            <select
              className={styles.select}
              data-testid="translation-target-language"
              value={safeTarget}
              onChange={(event) => setTargetLanguage(event.target.value)}
            >
              {languageOptions.map((language) => (
                <option key={language} value={language}>
                  {language.toUpperCase()}
                </option>
              ))}
            </select>
          </label>
        </div>
        <div className={styles.proofNote}>
          <LockKeyholeIcon />
          <p>
            Saving routes and running the Rust translation test endpoint require a signed-in owner session. This panel
            only shapes the next safe dry-run proof.
          </p>
        </div>
      </section>
    </div>
  );
}

export function TranslationMeshPreview({ overview }: { overview: AdminOverview }) {
  const mesh = useTranslationMeshData(overview.guildId);
  const [message, setMessage] = useState("Welcome to the test mesh. Reply in your language and TJARVIS will fan it out.");
  const [targetLanguage, setTargetLanguage] = useState(mesh.languageOptions.includes("fr") ? "fr" : mesh.languageOptions[1] ?? "fr");

  return (
    <div className={cn(styles.previewPanel, styles.translationPreviewPanel)} data-testid="translation-preview-panel">
      <section className={styles.livePanel}>
        <div className={styles.panelHead}>
          <div>
            <p className="context-label">Discord Preview</p>
            <h3>Owner-facing fanout preview</h3>
          </div>
          <StatusPill state={mesh.providerState}>{mesh.providerLabel}</StatusPill>
        </div>
        <label className={styles.messageField}>
          <span>Sample source message</span>
          <Textarea
            data-testid="translation-preview-message"
            value={message}
            onChange={(event) => setMessage(event.target.value)}
          />
        </label>
        <label className={styles.inlineSelect}>
          <span>Preview target</span>
          <select
            className={styles.select}
            data-testid="translation-preview-target"
            value={targetLanguage}
            onChange={(event) => setTargetLanguage(event.target.value)}
          >
            {mesh.languageOptions.map((language) => (
              <option key={language} value={language}>
                {language.toUpperCase()}
              </option>
            ))}
          </select>
        </label>
      </section>

      <section className={styles.discordPreviewCard} aria-label="Translation Discord preview">
        <div className={styles.discordMessage}>
          <strong>Member in #{mesh.primaryChannelLabel}</strong>
          <p>{message}</p>
        </div>
        <div className={cn(styles.discordMessage, styles.translated)}>
          <strong>TJARVIS Translation Webhook</strong>
          <p>
            [{targetLanguage.toUpperCase()} dry-run preview] {message}
          </p>
          <small>Actual translated text requires the signed-in Rust dry-run test endpoint.</small>
        </div>
      </section>
    </div>
  );
}

export function TranslationMeshProof({ overview }: { overview: AdminOverview }) {
  const mesh = useTranslationMeshData(overview.guildId);

  const proofRows = [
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
      <div className={styles.proofNote}>
        <RadioTowerIcon />
        <p>
          Next safe step: complete Discord OAuth, run the mesh doctor, then execute one controlled dry-run translation
          test before any live Discord output is approved.
        </p>
      </div>
    </div>
  );
}

function TranslationStat({ label, value, state }: { label: string; value: string; state: ReadinessState }) {
  return (
    <span className={styles.statCell}>
      <StatusIcon state={state} />
      <b>{value}</b>
      <small>{label}</small>
    </span>
  );
}

function useTranslationMeshData(guildId: string) {
  const guild = encodeURIComponent(guildId);
  const groupsQuery = useTranslationQuery<TranslationGroupsPayload>(`translation/groups?guild_id=${guild}`);
  const routesQuery = useTranslationQuery<TranslationRoutesPayload>(`translation/routes?guild_id=${guild}`);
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

  const languageOptions = useMemo(() => {
    const languages = new Set<string>();
    for (const group of groups) {
      for (const channel of group.channels) {
        languages.add(channel.language);
      }
    }
    for (const language of fallbackLanguages) {
      languages.add(language);
    }
    return Array.from(languages).sort();
  }, [groups]);

  const primaryChannelLabel = groups[0]?.channels[0]?.channel_id
    ? shortChannel(groups[0].channels[0].channel_id)
    : "source";

  const provider = providerQuery.data;
  const doctor = doctorQuery.data;
  const messageLinks = messageLinksQuery.data;
  const reactionMirrors = reactionMirrorsQuery.data;

  return {
    groups,
    routes,
    languageOptions,
    primaryChannelLabel,
    groupsState: stateFromResult(groupsQuery.data, groupsQuery.isFetching),
    routesState: stateFromResult(routesQuery.data, routesQuery.isFetching),
    groupsStatusLabel: labelFromResult(groupsQuery.data, groupsQuery.isFetching),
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
  const response = await fetch(`/api/tjarvis/${path}`, { cache: "no-store" });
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

function stateFromResult(result: ApiResult<unknown> | undefined, isFetching: boolean): ReadinessState {
  if (isFetching && !result) {
    return "dry-run";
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

function shortChannel(channelId: string) {
  return `#...${channelId.slice(-6)}`;
}
