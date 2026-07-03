import Link from "next/link";
import { motion } from "framer-motion";
import { ActivityIcon, ArrowRightIcon, DatabaseIcon } from "lucide-react";

import type { ActivityEvent, AdminOverview } from "@/lib/admin-types";
import { Button } from "@/components/ui/button";
import { Progress } from "@/components/ui/progress";
import { ScrollArea } from "@/components/ui/scroll-area";
import { moduleHubIds, proofQueue, studioHubIds, studioIcons, type MissionStudio, type ModuleItem } from "@/components/data/modules-data";
import { findModule, findStudioById, findStudioForRoute, launchProgress, normalizeRoute } from "@/components/data/route-helpers";
import { FlowTabsShowcase } from "@/components/console/flow-panel";
import { ModuleDrawer } from "@/components/shell/module-drawer";
import { StatusIcon, StatusPill, statusClass, statusLabel, toReadiness } from "@/components/shared/status";
import { cn } from "@/lib/utils";

export function OverviewPage({ overview }: { overview: AdminOverview }) {
  return (
    <div className="module-home">
      <section className="module-hero-shell">
        <div className="module-hero-copy">
          <h2>Build your server from modules.</h2>
          <p>
            Add the workflows you need, then open a studio to preview, tune, and prove each one before it posts.
          </p>
          <div className="module-hero-actions">
            <Button asChild size="lg">
              <Link href="/admin/modules">
                Browse modules
                <ArrowRightIcon data-icon="inline-end" />
              </Link>
            </Button>
            <Button asChild variant="outline" size="lg">
              <Link href="/admin/guide">Launch guide</Link>
            </Button>
          </div>
        </div>

        <div className="module-status-rail">
          <span>
            <strong>{overview.guildName}</strong>
            <small>{overview.writeMode === "live" ? "Live mode armed" : "Dry-run protected"}</small>
          </span>
          <span>
            <strong>{launchProgress()}%</strong>
            <small>launch confidence</small>
          </span>
          <Progress value={launchProgress()} />
          <div className="module-status-actions">
            <StatusPill state={overview.apiMode === "rust" ? "ready" : "dry-run"}>
              {overview.apiMode === "rust" ? "Server data" : "Sample data"}
            </StatusPill>
            <StatusPill state={overview.writeMode === "live" ? "blocked" : "dry-run"}>
              {overview.writeMode === "live" ? "Live armed" : "Dry-run"}
            </StatusPill>
          </div>
        </div>
      </section>

      <section className="module-board-grid">
        <ModuleLaunchGrid overview={overview} />
        <StudioShelf />
      </section>

      <section className="ops-board-grid is-compact">
        <ProofQueuePanel overview={overview} />
        <SystemRail overview={overview} />
      </section>

      <section className="ops-lower-grid">
        <FlowTabsShowcase overview={overview} defaultFlow="get-ready" />
        <ActivityFeed activity={overview.activity} />
      </section>
    </div>
  );
}

export function ModuleLaunchGrid({ overview }: { overview: AdminOverview }) {
  const hubModules = moduleHubIds
    .map((id) => findModule(id))
    .filter(Boolean) as ModuleItem[];
  return (
    <section className="module-launch-panel">
      <div className="panel-heading">
        <div>
          <p className="context-label">Module Hub</p>
          <h2>Add a module, then tune it in its studio.</h2>
        </div>
        <ModuleDrawer overview={overview} trigger="button" />
      </div>
      <div className="module-launch-grid">
        {hubModules.map((item, index) => (
          <motion.div
            key={item.id}
            initial={{ opacity: 0, y: 8 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ delay: index * 0.035, duration: 0.18, ease: "easeOut" }}
          >
            <ModuleLaunchCard item={item} />
          </motion.div>
        ))}
      </div>
    </section>
  );
}

export function ModuleLaunchCard({ item }: { item: ModuleItem }) {
  const Icon = item.icon;
  const studio = findStudioForRoute(normalizeRoute(item.href.replace(/^\/admin\/?/, "")));
  return (
    <article className={cn("module-launch-card", statusClass(item.status))}>
      <div className="module-launch-top">
        <span className={cn("module-icon", statusClass(item.status))}>
          <Icon />
        </span>
        <StatusPill state={item.status}>{statusLabel(item.status)}</StatusPill>
      </div>
      <div className="module-launch-copy">
        <small>{item.category}</small>
        <h3>{item.title}</h3>
        <p>{item.benefit}</p>
      </div>
      <div className="module-launch-actions">
        <Button asChild size="sm" variant={item.status === "planning" ? "outline" : "default"}>
          <Link href={item.href}>{item.status === "planning" ? "Add module" : "Open module"}</Link>
        </Button>
        {studio ? (
          <Button asChild size="sm" variant="outline">
            <Link href={studio.href}>Studio</Link>
          </Button>
        ) : null}
      </div>
    </article>
  );
}

export function StudioShelf() {
  const studios = studioHubIds
    .map((id) => findStudioById(id))
    .filter(Boolean) as MissionStudio[];
  return (
    <section className="studio-shelf-panel">
      <div className="panel-heading">
        <div>
          <p className="context-label">Studios</p>
          <h2>Focused edit spaces.</h2>
        </div>
        <Button asChild variant="outline" size="sm">
          <Link href="/admin/modules">All studios</Link>
        </Button>
      </div>
      <div className="studio-shelf-list">
        {studios.map((studio) => {
          const Icon = studioIcons[studio.theme];
          return (
            <Link href={studio.href} className={cn("studio-shelf-row", statusClass(studio.status))} key={studio.id}>
              <span className={cn("module-icon", statusClass(studio.status))}>
                <Icon />
              </span>
              <span>
                <strong>{studio.title}</strong>
                <small>{studio.primaryFact}</small>
              </span>
              <ArrowRightIcon />
            </Link>
          );
        })}
      </div>
    </section>
  );
}

export function ProofQueuePanel({ overview }: { overview: AdminOverview }) {
  return (
    <section className="cockpit-panel proof-queue-panel">
      <div className="panel-heading">
        <div>
          <p className="context-label">Proof Queue</p>
          <h2>Fastest safe path to live confidence.</h2>
        </div>
        <StatusPill state={overview.writeMode === "live" ? "blocked" : "dry-run"}>
          {overview.writeMode === "live" ? "Live armed" : "Dry-run"}
        </StatusPill>
      </div>
      <ScrollArea className="proof-scroll">
        <div className="proof-queue">
          {proofQueue.map((item, index) => (
            <Link href={item.href} className={cn("proof-card", statusClass(item.state))} key={item.id}>
              <b>{String(index + 1).padStart(2, "0")}</b>
              <span>
                <strong>{item.label}</strong>
                <small>{item.detail}</small>
              </span>
              <StatusIcon state={item.state} />
            </Link>
          ))}
        </div>
      </ScrollArea>
    </section>
  );
}

export function SystemRail({ overview }: { overview: AdminOverview }) {
  return (
    <section className="cockpit-panel system-rail">
      <div className="rail-meter">
        <span>Launch confidence</span>
        <strong>{launchProgress()}%</strong>
        <Progress value={launchProgress()} />
      </div>
      <div className="rail-list">
        {overview.safetySignals.slice(0, 4).map((signal) => (
          <div className="rail-row" key={signal.label}>
            <StatusIcon state={toReadiness(signal.state)} />
            <span>
              <strong>{signal.label}</strong>
              <small>{signal.detail}</small>
            </span>
          </div>
        ))}
      </div>
      <div className="rail-backup">
        <DatabaseIcon />
        <span>
          <strong>{overview.backup.label}</strong>
          <small>{overview.backup.detail}</small>
        </span>
      </div>
    </section>
  );
}




export function ActivityFeed({ activity }: { activity: ActivityEvent[] }) {
  return (
    <section className="activity-feed">
      <div className="panel-heading">
        <div>
          <p className="context-label">Activity</p>
          <h2>Recent proof and warnings</h2>
        </div>
        <ActivityIcon />
      </div>
      <div className="activity-list">
        {activity.map((event) => (
          <div className="activity-row" key={event.id}>
            <StatusIcon state={toReadiness(event.state)} />
            <div>
              <strong>{event.summary}</strong>
              <small>{event.time} · {event.actor} · {event.route}</small>
            </div>
          </div>
        ))}
      </div>
    </section>
  );
}
