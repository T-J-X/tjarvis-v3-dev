import { TaskBanner } from "@/components/console/task-banner";
import type { AdminOverview } from "@/lib/admin-types";
import { missionStudios, modules, taskFlows } from "@/components/data/modules-data";
import { launchProgress } from "@/components/console/overview-readiness";
import { Progress } from "@/components/ui/progress";
import styles from "@/components/console/flow-panel.module.css";
import { FlowTabsShowcase } from "@/components/console/flow-panel";
import { ModuleCard } from "@/components/modules/module-card";

export function MissionStudiosPage({ overview }: { overview: AdminOverview }) {
  const laterModules = modules.filter((item) => ["levels", "birthdays", "reputation", "music"].includes(item.id));
  return (
    <div className="page-stack task-flow-page">
      <TaskBanner title="Choose a workflow" detail={<>{taskFlows.length} workflows · {missionStudios.length} studios</>}>
        <div className={styles.moduleSummary}>
          Launch checks
          <Progress value={launchProgress(overview)} aria-label="Launch checks passed" />
        </div>
      </TaskBanner>
      <FlowTabsShowcase overview={overview} defaultFlow="member-setup" />

      <section className={styles.planned}>
        <div>
          <p className="context-label">Roadmap</p>
          <h2>Planned Modules</h2>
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
