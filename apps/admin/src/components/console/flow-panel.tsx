import Link from "next/link";
import { ArrowRightIcon } from "lucide-react";

import type { AdminOverview } from "@/lib/admin-types";
import { Button } from "@/components/ui/button";
import { Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from "@/components/ui/card";
import { Progress } from "@/components/ui/progress";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { taskFlows, type OwnerTask, type TaskFlow, type TaskFlowId } from "@/components/data/modules-data";
import { ownerTasksForFlow, readinessPercent } from "@/components/data/route-helpers";
import { StatusPill, statusClass, statusLabel } from "@/components/shared/status";
import { cn } from "@/lib/utils";

export function FlowTabsShowcase({
  overview,
  defaultFlow,
}: {
  overview: AdminOverview;
  defaultFlow: TaskFlowId;
}) {
  return (
    <Tabs defaultValue={defaultFlow} className="owner-flow-tabs">
      <TabsList variant="line" className="owner-flow-list" aria-label="Owner task flows">
        {taskFlows.map((flow) => (
          <TabsTrigger value={flow.id} key={flow.id}>
            {flow.label}
          </TabsTrigger>
        ))}
      </TabsList>
      {taskFlows.map((flow) => (
        <TabsContent value={flow.id} key={flow.id}>
          <FlowPanel flow={flow} overview={overview} />
        </TabsContent>
      ))}
    </Tabs>
  );
}

export function FlowPanel({ flow, overview }: { flow: TaskFlow; overview: AdminOverview }) {
  const tasks = ownerTasksForFlow(flow);
  return (
    <section className="flow-panel">
      <Card className="flow-summary-card">
        <CardHeader>
          <CardTitle>{flow.title}</CardTitle>
          <CardDescription>{flow.description}</CardDescription>
          <CardAction>
            <Button asChild size="sm">
              <Link href={flow.href}>
                Start
                <ArrowRightIcon data-icon="inline-end" />
              </Link>
            </Button>
          </CardAction>
        </CardHeader>
        <CardContent>
          <div className="flow-readiness">
            <Progress value={readinessPercent(tasks)} />
            <span>{readinessPercent(tasks)}% ready across this flow</span>
          </div>
          <div className="flow-proof-strip">
            <span>
              <b>{overview.writeMode === "live" ? "Armed" : "Protected"}</b>
              <small>posting mode</small>
            </span>
            <span>
              <b>{tasks.filter((task) => task.status === "blocked").length}</b>
              <small>blocked</small>
            </span>
            <span>
              <b>{tasks.filter((task) => task.status === "needs-proof").length}</b>
              <small>need proof</small>
            </span>
          </div>
        </CardContent>
      </Card>
      <div className="flow-task-list">
        {tasks.map((task) => (
          <TaskRowCard key={task.id} task={task} />
        ))}
      </div>
    </section>
  );
}

export function TaskRowCard({ task, compact = false }: { task: OwnerTask; compact?: boolean }) {
  const Icon = task.icon;
  return (
    <Card className={cn("task-row-card", compact && "is-compact")} size="sm">
      <CardHeader>
        <span className={cn("module-icon", statusClass(task.status))}>
          <Icon />
        </span>
        <div>
          <CardTitle>{task.title}</CardTitle>
          <CardDescription>{task.description}</CardDescription>
        </div>
        <CardAction>
          <StatusPill state={task.status}>{statusLabel(task.status)}</StatusPill>
        </CardAction>
      </CardHeader>
      <CardFooter>
        <Button asChild variant={task.status === "blocked" ? "outline" : "default"} size="sm">
          <Link href={task.href}>
            Open
            <ArrowRightIcon data-icon="inline-end" />
          </Link>
        </Button>
        <span>{task.source === "studio" ? "Workspace" : "Task"}</span>
      </CardFooter>
    </Card>
  );
}
