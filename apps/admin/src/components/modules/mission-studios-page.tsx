import { Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Progress } from "@/components/ui/progress";
import type { AdminOverview } from "@/lib/admin-types";
import { missionStudios, modules, taskFlows } from "@/components/data/modules-data";
import { launchProgress } from "@/components/data/route-helpers";
import { FlowTabsShowcase } from "@/components/console/flow-panel";
import { ModuleCard } from "@/components/modules/module-card";
import { StatusPill } from "@/components/shared/status";

export function MissionStudiosPage({ overview }: { overview: AdminOverview }) {
  const laterModules = modules.filter((item) => ["levels", "birthdays", "reputation", "music"].includes(item.id));
  return (
    <div className="page-stack task-flow-page">
      <section className="flow-hero">
        <div>
          <h2>Choose the job. The app opens the right controls.</h2>
          <p>
            TJARVIS now hides backend-shaped routes behind four owner flows. Pick the outcome,
            inspect the proof, and only publish when the route is safe.
          </p>
        </div>
        <Card className="flow-hero-card" size="sm">
          <CardHeader>
            <CardTitle>{overview.guildName}</CardTitle>
            <CardDescription>Current operating mode</CardDescription>
            <CardAction>
              <StatusPill state={overview.writeMode === "live" ? "ready" : "test-mode"}>
                {overview.writeMode === "live" ? "Live Discord" : "Test mode"}
              </StatusPill>
            </CardAction>
          </CardHeader>
          <CardContent>
            <Progress value={launchProgress()} />
            <span>{taskFlows.length} owner flows · {missionStudios.length} active workspaces</span>
          </CardContent>
        </Card>
      </section>

      <FlowTabsShowcase overview={overview} defaultFlow="member-setup" />

      <section className="later-shelf">
        <div>
          <p className="context-label">Coming Later</p>
          <h2>Planned modules stay visible, but not in the main path.</h2>
        </div>
        <div className="later-module-row">
          {laterModules.map((item) => (
            <ModuleCard item={item} key={item.id} />
          ))}
        </div>
      </section>
    </div>
  );
}
