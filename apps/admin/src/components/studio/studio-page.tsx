"use client";

import Link from "next/link";
import { ArrowRightIcon } from "lucide-react";

import type { AdminSession } from "@/lib/admin-auth";
import type { AdminOverview } from "@/lib/admin-types";
import { Button } from "@/components/ui/button";
import { Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from "@/components/ui/card";
import { Progress } from "@/components/ui/progress";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { studioIcons, type MissionStudio } from "@/components/data/modules-data";
import { StatusPill, statusClass, statusLabel, statusScore } from "@/components/shared/status";
import { StudioServerPanel } from "@/components/studio/studio-endpoints";
import { renderStudioPreview, renderStudioProof, renderStudioWorkbench } from "@/components/studio/studio-workbenches";
import { cn } from "@/lib/utils";

export function StudioPage({
  studio,
  overview,
  session,
}: {
  studio: MissionStudio;
  overview: AdminOverview;
  session: AdminSession;
}) {
  const Icon = studioIcons[studio.theme];
  return (
    <div className={cn("studio-page", "studio-workflow-page", `studio-page-${studio.theme}`)}>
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
            <a href="#studio-controls">
              {studio.actionLabel}
              <ArrowRightIcon data-icon="inline-end" />
            </a>
          </Button>
          <Button asChild variant="outline">
            <Link href="/admin/doctor">Run Doctor</Link>
          </Button>
        </CardFooter>
      </Card>

      <Tabs defaultValue="configurations" className="studio-tabs">
        <TabsList variant="line" className="owner-flow-list" aria-label={`${studio.title} workbench`}>
          <TabsTrigger value="preview">Preview</TabsTrigger>
          <TabsTrigger value="proof">Proof</TabsTrigger>
          <TabsTrigger value="configurations">Configurations</TabsTrigger>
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
        <TabsContent value="configurations">
          <Card className="studio-tab-card" id="studio-controls">
            <CardHeader>
              <CardTitle>Rust-backed configurations</CardTitle>
              <CardDescription>{studio.tools.join(", ")}</CardDescription>
            </CardHeader>
            <CardContent>
              <StudioServerPanel studio={studio} overview={overview} />
              {renderStudioWorkbench(studio, overview, session)}
            </CardContent>
          </Card>
        </TabsContent>
      </Tabs>
    </div>
  );
}
