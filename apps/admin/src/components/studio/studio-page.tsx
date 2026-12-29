"use client";

import Link from "next/link";
import { PublishingModeControl } from "@/components/shared/publishing-mode-control";
import { ArrowDownIcon, ArrowRightIcon, ChevronRightIcon, HouseIcon } from "lucide-react";
import kit from "@/components/dashboard/dashboard-kit.module.css";
import panel from "@/components/console/section-panel.module.css";
import glass from "@/components/shell/navigation-glass.module.css";
import mesh from "./translation-studio.module.css";

import type { AdminSession } from "@/lib/admin-auth";
import type { AdminOverview } from "@/lib/admin-types";
import { Accordion, AccordionContent, AccordionItem, AccordionTrigger } from "@/components/ui/accordion";
import { Button } from "@/components/ui/button";
import { Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from "@/components/ui/card";
import { routeCheck } from "@/components/console/overview-readiness";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { studioIcons, type MissionStudio } from "@/components/data/modules-data";
import { studioWorkspaceHref, studioWorkspaceTitle } from "@/components/data/route-helpers";
import { StatusPill, statusClass, toReadiness } from "@/components/shared/status";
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
  const check = routeCheck(overview, studio.href);
  const state = check ? toReadiness(check.state) : "planning";

  if (mode === "workspace") {
    const isEvents = studio.id === "events";
    const hasPanel = isEvents || studio.id === "translation";
    const separator = isEvents ? <ChevronRightIcon aria-hidden="true" /> : <span aria-hidden="true">/</span>;
    const readiness = (
      <CardAction>
        <StatusPill state={state} title={check?.detail}>{check?.label ?? "No check"}</StatusPill>
      </CardAction>
    );

    return (
      <div className={cn(
        "studio-page", "studio-workflow-page", "studio-builder-page", `studio-page-${studio.theme}`,
        hasPanel && [panel.surface, kit.workspace],
      )}>
        {hasPanel ? (
          <section className={panel.split} aria-labelledby="studio-task">
            <div className={panel.paper}>
              <div className={cn("studio-builder-shell-header", panel.topLine)}>
                <nav className={isEvents ? panel.crumbs : mesh.crumbs} aria-label="Breadcrumb">
                  <Link href="/admin" aria-label="Admin">
                    {isEvents && <HouseIcon aria-hidden="true" />}
                    <span>Admin</span>
                  </Link>
                  {separator}
                  <Link href="/admin/modules">{isEvents ? "Studios" : "Studio"}</Link>
                  {separator}
                  <Link href={studio.href} className={isEvents ? panel.capsule : undefined}>
                    {isEvents ? "Calendar" : "Translation"}
                  </Link>
                </nav>
                {readiness}
              </div>
              <div className={panel.headline}>
                <div>
                  <h2 id="studio-task" className={isEvents ? undefined : mesh.task}>
                    {isEvents ? "Schedule an event" : "Connect channels"}
                  </h2>
                  <p>{isEvents
                    ? "Choose a source, set a time and preview the Discord post."
                    : "Translate in one direction or link a group of channels."}</p>
                </div>
                <div className={panel.actions}>
                  <Button asChild>
                    <a href={isEvents ? "#recent-events" : "#linked-meshes"}>
                      {isEvents ? "Recent events" : "Linked meshes"}
                      <ArrowDownIcon aria-hidden="true" />
                    </a>
                  </Button>
                </div>
              </div>
            </div>
            <div className={glass.seam} aria-hidden="true" />
            <PublishingModeControl overview={overview} session={session} />
          </section>
        ) : (
          <>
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
          </>
        )}

        <Card className="studio-builder-shell">
          {!hasPanel && (
            <CardHeader className="studio-builder-shell-header">
              <span className={cn("module-icon", statusClass(state))}>
                <Icon />
              </span>
              <div>
                <CardTitle>{studioWorkspaceTitle(studio)}</CardTitle>
                <CardDescription>{studio.summary}</CardDescription>
              </div>
              {readiness}
            </CardHeader>
          )}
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
          <span className={cn("module-icon", statusClass(state))}>
            <Icon />
          </span>
          <div>
            <CardTitle>{studio.primaryFact}</CardTitle>
            <CardDescription>{studio.summary}</CardDescription>
          </div>
          <CardAction>
            <StatusPill state={state}>{check?.label ?? "No check"}</StatusPill>
          </CardAction>
        </CardHeader>
        <CardContent>
          <div className="flow-readiness">
            <span>{check?.detail || "No check reported for this route."}</span>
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
