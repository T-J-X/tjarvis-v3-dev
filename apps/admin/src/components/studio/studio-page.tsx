"use client";

import Link from "next/link";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { ArrowRightIcon, RadioTowerIcon } from "lucide-react";

import type { AdminSession } from "@/lib/admin-auth";
import type { AdminOverview } from "@/lib/admin-types";
import { Accordion, AccordionContent, AccordionItem, AccordionTrigger } from "@/components/ui/accordion";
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

        <Card className="studio-builder-shell">
          <CardHeader className="studio-builder-shell-header">
            <span className={cn("module-icon", statusClass(studio.status))}>
              <Icon />
            </span>
            <div>
              <CardTitle>{studio.title} Studio</CardTitle>
              <CardDescription>{studio.summary}</CardDescription>
            </div>
            <CardAction>
              <StatusPill state={studio.status}>{statusLabel(studio.status)}</StatusPill>
            </CardAction>
          </CardHeader>
          <CardContent className="studio-builder-shell-content">
            {renderStudioWorkbench(studio, overview, session)}
            <Accordion type="single" collapsible className="studio-advanced-accordion">
              <AccordionItem value="rust-endpoints">
                <AccordionTrigger>Advanced Rust endpoints</AccordionTrigger>
                <AccordionContent>
                  <StudioServerPanel studio={studio} overview={overview} />
                </AccordionContent>
              </AccordionItem>
            </Accordion>
          </CardContent>
          <CardFooter className="studio-builder-footer home-card-actions">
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
    <Card className="studio-publish-bar" size="sm">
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
          className="studio-publish-toggle"
          type="single"
          variant="outline"
          size="sm"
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
        <p className="studio-publish-detail">{publishingDetail}</p>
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
