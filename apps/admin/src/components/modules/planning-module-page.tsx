import { TaskBanner } from "@/components/console/task-banner";
import { AlertTriangleIcon, CheckCircle2Icon, XCircleIcon } from "lucide-react";

import { ModuleCard } from "@/components/modules/module-card";
import { StatusPill, statusLabel } from "@/components/shared/status";
import { modules, type ModuleItem } from "@/components/data/modules-data";

export function PlanningModulePage({ moduleItem }: { moduleItem: ModuleItem }) {
  const Icon = moduleItem.icon;
  const related = modules.filter((item) => item.category === moduleItem.category && item.id !== moduleItem.id).slice(0, 3);
  return (
    <div className="page-stack">
      <TaskBanner title="Planned changes" detail={moduleItem.next}>
        <Icon aria-hidden="true" />
        <StatusPill state={moduleItem.status}>{statusLabel(moduleItem.status)}</StatusPill>
      </TaskBanner>

      <section className="planning-board">
        <div>
          <h3>Availability</h3>
          <p>These controls are still in development. No changes will be sent to Discord.</p>
        </div>
        <ul className="truth-list">
          <li>
            <CheckCircle2Icon />
            <span>You can review the plan for this module.</span>
          </li>
          <li>
            <AlertTriangleIcon />
            <span>The module still needs a working connection to Discord.</span>
          </li>
          <li>
            <XCircleIcon />
            <span>This page cannot enable the module.</span>
          </li>
        </ul>
      </section>

      <section className="related-strip">
        <div>
          <h2>Related modules</h2>
        </div>
        <div className="module-card-grid compact">
          {related.map((item) => (
            <ModuleCard item={item} key={item.id} />
          ))}
        </div>
      </section>
    </div>
  );
}
