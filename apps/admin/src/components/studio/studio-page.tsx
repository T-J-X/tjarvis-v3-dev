"use client";

import Link from "next/link";
import { PublishingModeControl } from "@/components/shared/publishing-mode-control";
import { ArrowDownIcon, ArrowRightIcon } from "lucide-react";
import kit from "@/components/dashboard/dashboard-kit.module.css";
import panel from "@/components/console/section-panel.module.css";
import glass from "@/components/shell/navigation-glass.module.css";

import type { AdminSession } from "@/lib/admin-auth";
import type { AdminOverview } from "@/lib/admin-types";
import { Accordion, AccordionContent, AccordionItem, AccordionTrigger } from "@/components/ui/accordion";
import { Button } from "@/components/ui/button";
import { Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from "@/components/ui/card";
import { routeCheck } from "@/components/console/overview-readiness";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import type { MissionStudio } from "@/components/data/modules-data";
import { studioWorkspaceHref } from "@/components/data/route-helpers";
import { StatusPill, toReadiness } from "@/components/shared/status";
import { StudioServerPanel } from "@/components/studio/studio-endpoints";
import { renderStudioPreview, renderStudioProof, renderStudioWorkbench } from "@/components/studio/studio-workbenches";
import { cn } from "@/lib/utils";

const studioHeadings: Record<string, string> = {
  events: "Schedule an event",
  translation: "Connect channels",
  webhooks: "Manage identities",
  welcome: "Welcome members",
  tickets: "Set up tickets",
  commands: "Manage commands",
  roles: "Set up role panels",
  polls: "Review polls and giveaways",
  safety: "Review moderation",
  readiness: "Check server access",
  ops: "Review server settings",
};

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
  const check = routeCheck(overview, studio.href);
  const state = check ? toReadiness(check.state) : "planning";
  const workspace = mode === "workspace";
  const isEvents = studio.id === "events";
  const isMesh = studio.id === "translation";
  const current = isEvents ? "Calendar" : isMesh ? "Translation" : studio.title;
  const className = cn(
    "studio-page studio-workflow-page", `studio-page-${studio.theme}`,
    workspace && "studio-builder-page", panel.surface, kit.workspace,
  );

  const introduction = (
    <section
      className={cn(panel.split, !workspace && "studio-command-card")}
      aria-labelledby="studio-task"
    >
      <div className={panel.paper} data-console-banner>
        <div className={cn("studio-builder-shell-header", panel.topLine)}>
          <nav className={panel.crumbs} aria-label="Breadcrumb">
            <Link href="/admin">Admin</Link>
            <span aria-hidden="true">/</span>
            <Link href="/admin/modules">Studio</Link>
            <span aria-hidden="true">/</span>
            {workspace ? (
              <Link href={studio.href} className={panel.current} aria-current="location">{current}</Link>
            ) : (
              <span className={panel.current} aria-current="page">{current}</span>
            )}
          </nav>
          <CardAction>
            <StatusPill state={state} title={check?.detail}>{check?.label ?? "No check"}</StatusPill>
          </CardAction>
        </div>
        <div className={panel.headline}>
          <div>
            <h2 id="studio-task">{studioHeadings[studio.id] ?? studio.title}</h2>
            <p>{!workspace ? studio.primaryFact : isEvents
              ? "Choose a source, set a time and preview the Discord post."
              : isMesh ? "Translate in one direction or link a group of channels." : studio.summary}</p>
          </div>
          {workspace && (isEvents || isMesh) && (
            <div className={panel.actions}>
              <Button asChild>
                <a href={isEvents ? "#recent-events" : "#linked-meshes"}>
                  {isEvents ? "Recent events" : "Linked meshes"}
                  <ArrowDownIcon aria-hidden="true" />
                </a>
              </Button>
            </div>
          )}
        </div>
      </div>
      <div className={glass.seam} aria-hidden="true" />
      {workspace ? (
        <PublishingModeControl overview={overview} session={session} />
      ) : (
        <div className={panel.overviewActions}>
          <div className="flow-readiness">{check?.detail || "No check reported for this route."}</div>
          <div className="home-card-actions">
            <Button asChild>
              <Link href={studioWorkspaceHref(studio)}>
                {studio.actionLabel}
                <ArrowRightIcon data-icon="inline-end" />
              </Link>
            </Button>
            <Button asChild variant="outline">
              <Link href="/admin/doctor">Run Doctor</Link>
            </Button>
          </div>
        </div>
      )}
    </section>
  );

  if (workspace) {
    return (
      <div className={className}>
        {introduction}
        <Card className="studio-builder-shell">
          <CardContent className="studio-builder-shell-content">
            {renderStudioWorkbench(studio, overview, session)}
            <Accordion type="single" collapsible className="studio-advanced-accordion">
              <AccordionItem value="rust-endpoints">
                <AccordionTrigger>Advanced service details</AccordionTrigger>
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
    <div className={className}>
      {introduction}
      <Tabs defaultValue="preview" className="studio-tabs">
        <TabsList variant="line" className="owner-flow-list" aria-label={`${studio.title} workbench`}>
          <TabsTrigger value="preview">Preview</TabsTrigger>
          <TabsTrigger value="proof">Proof</TabsTrigger>
        </TabsList>
        <TabsContent value="preview">
          <Card className="studio-tab-card">
            <CardHeader>
              <CardTitle>Owner preview</CardTitle>
              <CardDescription>Check the preview before posting to Discord.</CardDescription>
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
