import Link from "next/link";
import { ArrowRightIcon, ChevronRightIcon } from "lucide-react";

import type { AdminOverview } from "@/lib/admin-types";
import { Button } from "@/components/ui/button";
import { Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Progress } from "@/components/ui/progress";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { taskFlows, type OwnerTask, type TaskFlow, type TaskFlowId } from "@/components/data/modules-data";
import { ownerTasksForFlow } from "@/components/data/route-helpers";
import { StatusPill, statusClass, toReadiness } from "@/components/shared/status";
import { usePublishingStatus } from "@/components/shared/api-health-provider";
import { flowChecks, overviewNote, routeCheck } from "./overview-readiness";
import { cn } from "@/lib/utils";
import styles from "./flow-panel.module.css";

export function FlowTabsShowcase({
  overview,
  defaultFlow,
}: {
  overview: AdminOverview;
  defaultFlow: TaskFlowId;
}) {
  return (
    <Tabs defaultValue={defaultFlow} className={cn("owner-flow-tabs", styles.flows)}>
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
              <Link href={flow.href} aria-label={`Start ${flow.title}`}>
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
          <div className={styles.totals}>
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
      <div className={styles.tasks}>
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
    <Link href={task.href} className={cn("task-row-card", styles.task)}>
      <span className={cn("module-icon", statusClass(status))}>
        <Icon aria-hidden="true" />
      </span>
      <span className={styles.taskName}>
        <strong><span className="sr-only">Open </span>{task.title}</strong>
        <span>{task.description}</span>
      </span>
      <CardAction className={styles.result}>
        <StatusPill state={check ? status : "paused"} title={check && overviewNote(check.detail)}>{check?.label ?? "No check"}</StatusPill>
      </CardAction>
      <ChevronRightIcon aria-hidden="true" className={styles.chevron} />
    </Link>
  );
}
