import Link from "next/link";
import { ArrowRightIcon } from "lucide-react";

import type { AdminOverview } from "@/lib/admin-types";
import { Button } from "@/components/ui/button";
import { Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from "@/components/ui/card";
import { Progress } from "@/components/ui/progress";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { taskFlows, type OwnerTask, type TaskFlow, type TaskFlowId } from "@/components/data/modules-data";
import { ownerTasksForFlow } from "@/components/data/route-helpers";
import { StatusPill, statusClass, toReadiness } from "@/components/shared/status";
import { usePublishingStatus } from "@/components/shared/api-health-provider";
import { flowChecks, routeCheck } from "./overview-readiness";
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
  const publishing = usePublishingStatus();
  const checks = flowChecks(overview, tasks.map((task) => task.href));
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
            {checks.total ? (
              <>
                <Progress aria-label="Flow checks passed" value={Math.round(100 * checks.passed / checks.total)} />
                <span>{checks.passed} of {checks.total} reported checks passed</span>
              </>
            ) : <span>No checks reported for this flow.</span>}
          </div>
          <div className="flow-proof-strip">
            <span>
              <b>{publishing.label}</b>
              <small>posting mode</small>
            </span>
            <span>
              <b>{checks.total ? checks.blocked : "—"}</b>
              <small>blocked</small>
            </span>
            <span>
              <b>{checks.total ? checks.review : "—"}</b>
              <small>review</small>
            </span>
          </div>
        </CardContent>
      </Card>
      <div className="flow-task-list">
        {tasks.map((task) => (
          <TaskRowCard key={task.id} task={task} check={routeCheck(overview, task.href)} />
        ))}
      </div>
    </section>
  );
}

function TaskRowCard({ task, check }: { task: OwnerTask; check: ReturnType<typeof routeCheck> }) {
  const Icon = task.icon;
  const status = check ? toReadiness(check.state) : "planning";
  return (
    <Card className="task-row-card" size="sm">
      <CardHeader>
        <span className={cn("module-icon", statusClass(status))}>
          <Icon />
        </span>
        <div>
          <CardTitle>{task.title}</CardTitle>
          <CardDescription>{task.description}</CardDescription>
        </div>
        <CardAction>
          <StatusPill state={status} title={check?.detail}>{check?.label ?? "No check"}</StatusPill>
        </CardAction>
      </CardHeader>
      <CardFooter>
        <Button asChild variant={check?.state === "blocked" ? "outline" : "default"} size="sm">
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
