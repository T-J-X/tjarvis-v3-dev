import { AlertTriangleIcon, CheckCircle2Icon, XCircleIcon } from "lucide-react";

import { ModuleCard } from "@/components/modules/module-card";
import { StatusPill, statusClass, statusLabel } from "@/components/shared/status";
import { modules, type ModuleItem } from "@/components/data/modules-data";
import { cn } from "@/lib/utils";

export function PlanningModulePage({ moduleItem }: { moduleItem: ModuleItem }) {
  const Icon = moduleItem.icon;
  const related = modules.filter((item) => item.category === moduleItem.category && item.id !== moduleItem.id).slice(0, 3);
  return (
    <div className="page-stack">
      <section className={cn("planning-hero", statusClass(moduleItem.status))}>
        <div className="module-hero-icon">
          <Icon />
        </div>
        <div>
          <p className="context-label">{moduleItem.category} Backlog</p>
          <h2>{moduleItem.title}</h2>
          <p>{moduleItem.benefit}</p>
        </div>
        <StatusPill state={moduleItem.status}>{statusLabel(moduleItem.status)}</StatusPill>
      </section>

      <section className="planning-board">
        <div>
          <p className="context-label">Next Safe Action</p>
          <h3>{moduleItem.next}</h3>
          <p>
            This route stays intentionally quieter until the workflow has enough real executor
            proof to deserve a full mission studio.
          </p>
        </div>
        <ul className="truth-list">
          <li>
            <CheckCircle2Icon />
            <span>Navigation and owner review surface are available.</span>
          </li>
          <li>
            <AlertTriangleIcon />
            <span>Backend parity and live Discord proof still decide launch status.</span>
          </li>
          <li>
            <XCircleIcon />
            <span>Do not present planning modules as complete owner workflows.</span>
          </li>
        </ul>
      </section>

      <section className="related-strip">
        <div>
          <p className="context-label">Nearby workflows</p>
          <h2>Use a full studio when the owner has a real job to finish.</h2>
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
