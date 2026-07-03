"use client";

import Link from "next/link";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { ArrowRightIcon, ListChecksIcon, RadioTowerIcon } from "lucide-react";

import type { AdminSession } from "@/lib/admin-auth";
import type { AdminOverview } from "@/lib/admin-types";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from "@/components/ui/card";
import { Progress } from "@/components/ui/progress";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { studioIcons, type MissionStudio } from "@/components/data/modules-data";
import { studioWorkspaceHref } from "@/components/data/route-helpers";
import { StatusPill, statusClass, statusLabel, statusScore } from "@/components/shared/status";
import { StudioServerPanel } from "@/components/studio/studio-endpoints";
import { renderStudioPreview, renderStudioProof, renderStudioWorkbench } from "@/components/studio/studio-workbenches";
import { cn } from "@/lib/utils";

export function StudioPage({
  studio,
  overview,
  session,
  mode = "overview",
}: {
  studio: MissionStudio;
  overview: AdminOverview;
  session: AdminSession;
  mode?: "overview" | "workspace";
}) {
  const Icon = studioIcons[studio.theme];

  if (mode === "workspace") {
    return (
      <div className={cn("studio-page", "studio-workflow-page", "studio-builder-page", `studio-page-${studio.theme}`)}>
        <nav className="studio-breadcrumbs" aria-label="Breadcrumb">
          <Link href="/admin">Admin</Link>
          <span>/</span>
          <Link href="/admin/modules">Studios</Link>
          <span>/</span>
          <Link href={studio.href}>{studio.title}</Link>
          <span>/</span>
          <strong>Studio</strong>
        </nav>

        <PublishingModeControl overview={overview} session={session} />
        <StudioGuidancePanel studio={studio} />

        <Card className="studio-tab-card studio-builder-card">
          <CardHeader>
            <span className={cn("module-icon", statusClass(studio.status))}>
              <Icon />
            </span>
            <div>
              <CardTitle>{studio.title} Studio</CardTitle>
              <CardDescription>{studio.tools.join(", ")}</CardDescription>
            </div>
            <CardAction>
              <StatusPill state={studio.status}>{statusLabel(studio.status)}</StatusPill>
            </CardAction>
          </CardHeader>
          <CardContent>
            <StudioServerPanel studio={studio} overview={overview} />
            {renderStudioWorkbench(studio, overview, session)}
          </CardContent>
          <CardFooter className="home-card-actions">
            <Button asChild variant="outline">
              <Link href={studio.href}>Back to overview</Link>
            </Button>
            <Button asChild variant="outline">
              <Link href="/admin/doctor">Run Doctor</Link>
            </Button>
          </CardFooter>
        </Card>
      </div>
    );
  }

  return (
    <div className={cn("studio-page", "studio-workflow-page", `studio-page-${studio.theme}`)}>
      <nav className="studio-breadcrumbs" aria-label="Breadcrumb">
        <Link href="/admin">Admin</Link>
        <span>/</span>
        <Link href="/admin/modules">Studios</Link>
        <span>/</span>
        <strong>{studio.title}</strong>
      </nav>

      <Card className="studio-command-card">
        <CardHeader>
          <span className={cn("module-icon", statusClass(studio.status))}>
            <Icon />
          </span>
          <div>
            <CardTitle>{studio.primaryFact}</CardTitle>
            <CardDescription>{studio.summary}</CardDescription>
          </div>
          <CardAction>
            <StatusPill state={studio.status}>{statusLabel(studio.status)}</StatusPill>
          </CardAction>
        </CardHeader>
        <CardContent>
          <div className="flow-readiness">
            <Progress value={statusScore(studio.status)} />
            <span>{statusScore(studio.status)}% route confidence</span>
          </div>
        </CardContent>
        <CardFooter className="home-card-actions">
          <Button asChild>
            <Link href={studioWorkspaceHref(studio)}>
              {studio.actionLabel}
              <ArrowRightIcon data-icon="inline-end" />
            </Link>
          </Button>
          <Button asChild variant="outline">
            <Link href="/admin/doctor">Run Doctor</Link>
          </Button>
        </CardFooter>
      </Card>

      <Tabs defaultValue="preview" className="studio-tabs">
        <TabsList variant="line" className="owner-flow-list" aria-label={`${studio.title} workbench`}>
          <TabsTrigger value="preview">Preview</TabsTrigger>
          <TabsTrigger value="proof">Proof</TabsTrigger>
        </TabsList>
        <TabsContent value="preview">
          <Card className="studio-tab-card">
            <CardHeader>
              <CardTitle>Owner preview</CardTitle>
              <CardDescription>What the server owner should understand before a live action.</CardDescription>
            </CardHeader>
            <CardContent>
              {renderStudioPreview(studio, overview, session)}
            </CardContent>
          </Card>
        </TabsContent>
        <TabsContent value="proof">
          <Card className="studio-tab-card">
            <CardHeader>
              <CardTitle>Proof gate</CardTitle>
              <CardDescription>{studio.proof}</CardDescription>
            </CardHeader>
            <CardContent>
              {renderStudioProof(studio, overview, session)}
            </CardContent>
          </Card>
        </TabsContent>
      </Tabs>
    </div>
  );
}

type StudioGuidance = {
  title: string;
  summary: string;
  build: string[];
  proof: string[];
};

const guidanceByStudioId: Record<string, StudioGuidance> = {
  translation: {
    title: "Build a mirrored mesh",
    summary: "Assign one real Discord text channel to each language. A message in any row fans out to every other row.",
    build: [
      "Sync the guild channels and pick channels the bot can view, send to, and manage webhooks in.",
      "Add one channel row per language, such as EN general, FR general-french, and DE general-german.",
      "Save the mesh, run Doctor, then enable the group when provider health and webhooks are clean.",
    ],
    proof: [
      "Post a normal Discord message in one language channel.",
      "Confirm translated webhook messages appear in the other language channels.",
      "React after linked translated messages exist, then check message-link and reaction receipts.",
    ],
  },
  events: {
    title: "Build an event post",
    summary: "Create the calendar entry, Discord preview, posting identity, and reminder path before scheduling output.",
    build: [
      "Choose a manual event or feed source and set daily, weekly, biweekly, triweekly, or permanent cadence.",
      "Pick the event channel and posting identity, then compose the Discord preview.",
      "Set reminders for daily UTC summary or minutes-before-event delivery.",
    ],
    proof: [
      "Check the three-week calendar window for the correct UTC Monday through Sunday dates.",
      "Preview the Discord post with the selected alias and channel.",
      "Queue one controlled reminder and verify Rust delivery receipts.",
    ],
  },
  webhooks: {
    title: "Build a posting identity",
    summary: "Create reusable Discord webhook identities for events, translations, welcomes, and module announcements.",
    build: [
      "Pick the target text channel and alias name.",
      "Add the avatar URL and generate or attach the Discord webhook.",
      "Save the identity before selecting it in Event Studio or Translation Studio.",
    ],
    proof: [
      "Send one signed test message through Rust.",
      "Confirm username and avatar match the preview in Discord.",
      "Check webhook health and delivery receipts before reuse.",
    ],
  },
  welcome: {
    title: "Build member entry flow",
    summary: "Prepare arrival, goodbye, role checks, and previews before any real join or leave executor is trusted.",
    build: [
      "Pick the welcome and goodbye channels.",
      "Write arrival and departure copy with member placeholders.",
      "Attach role guards or starter roles only after hierarchy checks are clean.",
    ],
    proof: [
      "Preview both messages with a real-looking member sample.",
      "Confirm the bot has channel and role permissions.",
      "Run one controlled join or leave proof before publishing.",
    ],
  },
  polls: {
    title: "Build a lifecycle post",
    summary: "Draft the question or giveaway, define close behavior, and keep audit output visible.",
    build: [
      "Draft the prompt, choices, entry rules, and close time.",
      "Choose the publish channel and posting identity.",
      "Set draw, close, reroll, or results behavior.",
    ],
    proof: [
      "Preview the full Discord card.",
      "Run the renderer and lifecycle checks.",
      "Verify close or draw receipts before live community use.",
    ],
  },
  commands: {
    title: "Build a command response",
    summary: "Create custom command copy, aliases, and cooldowns with renderer proof before arming the command.",
    build: [
      "Write the response body and choose whether it is public or ephemeral.",
      "Add aliases and cooldown rules.",
      "Save the command and run the renderer check.",
    ],
    proof: [
      "Confirm the rendered response matches the preview.",
      "Check alias collisions and cooldown state.",
      "Run one controlled command invocation in Discord.",
    ],
  },
  tickets: {
    title: "Build a ticket intake",
    summary: "Design the support panel, form questions, staff routing, close state, and transcript behavior together.",
    build: [
      "Create the ticket category and panel copy.",
      "Add form fields and staff routing targets.",
      "Define claim, close, archive, and transcript settings.",
    ],
    proof: [
      "Preview the public panel and private staff handoff.",
      "Open, claim, close, and archive one controlled ticket.",
      "Confirm transcript and audit receipts are visible.",
    ],
  },
  roles: {
    title: "Build a role panel",
    summary: "Publish self-serve role menus only after hierarchy, reaction, and repair checks are clean.",
    build: [
      "Choose the panel channel and role options.",
      "Bind labels, descriptions, and reaction or button behavior.",
      "Check role hierarchy before allowing mutations.",
    ],
    proof: [
      "Preview the panel exactly as Discord will show it.",
      "Test assignment and removal with a non-owner member.",
      "Confirm repair and receipt rows update after interaction.",
    ],
  },
  safety: {
    title: "Build a safety rule",
    summary: "Simulate detection, escalation, audit logging, and permission limits before any real moderation action.",
    build: [
      "Choose the rule trigger and matching scope.",
      "Set escalation, logging, and staff notification behavior.",
      "Check role hierarchy and rate-limit guardrails.",
    ],
    proof: [
      "Run the simulator against known clean and blocked messages.",
      "Confirm the audit case is recorded.",
      "Prove one narrow action only after Doctor passes.",
    ],
  },
  readiness: {
    title: "Build server readiness",
    summary: "Keep guild, channel, role, webhook, and Doctor state fresh before any studio publishes.",
    build: [
      "Sync guild context and verify cached channels, roles, and webhooks.",
      "Review permissions for every target channel.",
      "Run Doctor after Discord-side changes.",
    ],
    proof: [
      "Confirm channel cache timestamps are current.",
      "Resolve blocked permissions before enabling builders.",
      "Keep raw ids copyable but secondary to readable names.",
    ],
  },
  ops: {
    title: "Build operating controls",
    summary: "Use this workspace for access, privacy, backups, posting identities, logs, and quieter system checks.",
    build: [
      "Confirm owner access and session state.",
      "Review webhook registry, backups, retention, and audit logs.",
      "Keep later community modules scoped until their executors are proven.",
    ],
    proof: [
      "Check backup and log freshness.",
      "Verify sensitive controls require a signed owner session.",
      "Run Doctor after changing credentials or webhook settings.",
    ],
  },
};

function StudioGuidancePanel({ studio }: { studio: MissionStudio }) {
  const guidance = guidanceByStudioId[studio.id] ?? {
    title: `Build ${studio.title}`,
    summary: studio.summary,
    build: studio.stages,
    proof: [studio.proof],
  };

  return (
    <Card className="studio-guidance-card">
      <CardHeader>
        <span className={cn("module-icon", statusClass(studio.status))}>
          <ListChecksIcon />
        </span>
        <div>
          <CardTitle>{guidance.title}</CardTitle>
          <CardDescription>{guidance.summary}</CardDescription>
        </div>
        <CardAction>
          <StatusPill state={studio.status}>{statusLabel(studio.status)}</StatusPill>
        </CardAction>
      </CardHeader>
      <CardContent>
        <div className="studio-guidance-grid">
          <section>
            <strong>Build order</strong>
            <ol>
              {guidance.build.map((item) => (
                <li key={item}>{item}</li>
              ))}
            </ol>
          </section>
          <section>
            <strong>Proof checklist</strong>
            <ol>
              {guidance.proof.map((item) => (
                <li key={item}>{item}</li>
              ))}
            </ol>
          </section>
        </div>
      </CardContent>
    </Card>
  );
}

type AdminWriteModeResponse = {
  guildId: string;
  writeMode: "dry_run" | "live";
  defaultWriteMode: "dry_run" | "live";
  liveReady: boolean;
};

type ApiResult<T> = {
  ok: boolean;
  status: number;
  payload: T | null;
  error?: string;
};

function PublishingModeControl({ overview, session }: { overview: AdminOverview; session: AdminSession }) {
  const queryClient = useQueryClient();
  const guild = encodeURIComponent(overview.guildId);
  const query = useQuery({
    queryKey: ["admin-write-mode", overview.guildId],
    queryFn: () => fetchStudioAdminApi<AdminWriteModeResponse>(`admin/write-mode?guild_id=${guild}`),
    staleTime: 20_000,
    retry: false,
  });
  const mode = query.data?.ok ? query.data.payload?.writeMode ?? overview.writeMode : overview.writeMode;
  const updateMode = useMutation({
    mutationFn: (writeMode: "dry_run" | "live") =>
      fetchStudioAdminApi<AdminWriteModeResponse>("admin/write-mode", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          guild_id: overview.guildId,
          write_mode: writeMode,
          actor_user_id: session.user_id,
        }),
      }),
    onSuccess: async (result) => {
      if (result.ok) {
        await Promise.all([
          queryClient.invalidateQueries({ queryKey: ["admin-write-mode", overview.guildId] }),
          queryClient.invalidateQueries({ queryKey: ["admin-overview", overview.guildId] }),
        ]);
      }
    },
  });
  const result = updateMode.data;
  const liveReady = query.data?.ok ? Boolean(query.data.payload?.liveReady) : overview.apiMode === "rust";
  const publishingState = mode === "live" ? (liveReady ? "ready" : "blocked") : "test-mode";
  const publishingDetail =
    mode === "live"
      ? liveReady
        ? "Live Discord is armed and the Rust bot API is responding."
        : "Live Discord cannot be confirmed. The Rust bot API may be down, restarting, or missing live-write readiness."
      : "Discord publishing is protected; Studio actions are saved or previewed without live Discord output.";

  return (
    <Card className="studio-command-card">
      <CardHeader>
        <span className={cn("module-icon", `state-${publishingState}`)}>
          <RadioTowerIcon />
        </span>
        <div>
          <CardTitle>Discord publishing</CardTitle>
          <CardDescription>Choose whether Studio actions stay as saved previews or post to Discord.</CardDescription>
        </div>
        <CardAction>
          <StatusPill state={publishingState} title={publishingDetail} aria-label={publishingDetail}>
            {mode === "live" ? "Live Discord" : "Test mode"}
          </StatusPill>
        </CardAction>
      </CardHeader>
      <CardContent>
        <ToggleGroup
          type="single"
          variant="outline"
          value={mode}
          onValueChange={(value) => {
            if (value === "dry_run" || value === "live") {
              updateMode.mutate(value);
            }
          }}
          disabled={!session.authenticated || updateMode.isPending}
          aria-label="Discord publishing mode"
        >
          <ToggleGroupItem value="dry_run">Test mode</ToggleGroupItem>
          <ToggleGroupItem value="live">Live Discord</ToggleGroupItem>
        </ToggleGroup>
        {result && !result.ok ? (
          <Alert variant="destructive">
            <AlertTitle>Publishing mode was not changed</AlertTitle>
            <AlertDescription>{result.error ?? `Rust returned HTTP ${result.status}.`}</AlertDescription>
          </Alert>
        ) : null}
      </CardContent>
    </Card>
  );
}

async function fetchStudioAdminApi<T>(path: string, init?: RequestInit): Promise<ApiResult<T>> {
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
