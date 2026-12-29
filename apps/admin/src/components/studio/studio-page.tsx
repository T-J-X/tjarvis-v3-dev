"use client";

import Link from "next/link";
import { PublishingModeControl } from "@/components/shared/publishing-mode-control";
import { ArrowRightIcon } from "lucide-react";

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
            <span className={cn("module-icon", statusClass(state))}>
              <Icon />
            </span>
            <div>
              <CardTitle>{studioWorkspaceTitle(studio)}</CardTitle>
              <CardDescription>{studio.summary}</CardDescription>
            </div>
            <CardAction>
              <StatusPill state={state} title={check?.detail}>{check?.label ?? "No check"}</StatusPill>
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
