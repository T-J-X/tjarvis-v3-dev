import Link from "next/link";
import { motion } from "framer-motion";
import { ActivityIcon, ArrowRightIcon, DatabaseIcon, type LucideIcon } from "lucide-react";

import type { ActivityEvent, AdminOverview } from "@/lib/admin-types";
import { Button } from "@/components/ui/button";
import { Progress } from "@/components/ui/progress";
import { ScrollArea } from "@/components/ui/scroll-area";
import { missionStudios, modules, moduleHubIds, proofQueue, studioHubIds, studioIcons, type MissionStudio, type ModuleItem } from "@/components/data/modules-data";
import { findModule, findStudioById, findStudioForRoute, launchProgress, normalizeRoute, studioWorkspaceHref } from "@/components/data/route-helpers";
import { FlowTabsShowcase } from "@/components/console/flow-panel";
import { ModuleDrawer } from "@/components/shell/module-drawer";
import { StatusIcon, StatusPill, statusClass, statusLabel, toReadiness } from "@/components/shared/status";
import { OverviewHero, RightStatusRail, WorkflowCard, type MetricTileItem, type ProofItem } from "@/components/dashboard/dashboard-kit";
import { cn } from "@/lib/utils";
import styles from "./overview-page.module.css";

export function OverviewPage({ overview }: { overview: AdminOverview }) {
  const heroMetrics = overviewMetrics(overview);
  const railItems = overviewRailItems(overview);
  const modeState = overview.writeMode === "live" ? "ready" : "test-mode";

  return (
    <div className={styles.workspace}>
      <OverviewHero
        title={overview.writeMode === "live" ? "TJARVIS is live guarded." : "TJARVIS is protecting Discord."}
        summary={
          overview.apiMode === "rust"
            ? "Live status is coming from the Rust API. Pick the next workflow, send a test, then set live only when proof is clean."
            : "The console is using fallback data while the Rust API is unavailable. You can still review workflows and the next safe action."
        }
        modeLabel={overview.writeMode === "live" ? "Live Discord" : "Test mode"}
        modeState={modeState}
        score={launchProgress()}
        metrics={heroMetrics}
        primaryAction={{ label: "Events Studio", href: "/admin/events/studio" }}
        secondaryActions={[
          { label: "Translation Mesh", href: "/admin/translation/studio" },
          { label: "Run Doctor", href: "/admin/doctor" },
        ]}
      />

      <section className={styles.commandGrid}>
        <section className={styles.workflowPanel}>
          <div className="panel-heading">
            <div>
              <p className="context-label">Owner workflow</p>
              <h2>Choose the next job. TJARVIS opens the right controls.</h2>
            </div>
            <ModuleDrawer overview={overview} trigger="button" />
          </div>
          <div className={styles.workflowGrid}>
            {ownerWorkflowCards().map((item) => (
              <WorkflowCard
                key={item.title}
                title={item.title}
                description={item.description}
                href={item.href}
                icon={item.icon}
                state={item.state}
                actionLabel={item.actionLabel}
              />
            ))}
          </div>
        </section>
        <RightStatusRail
          title="Needs attention"
          state={railItems.some((item) => item.state === "blocked") ? "blocked" : railItems.some((item) => item.state === "needs-proof") ? "needs-proof" : "ready"}
          items={railItems}
          action={{ label: "Run Doctor", href: "/admin/doctor" }}
        />
      </section>

      <section className={cn(styles.opsGrid, styles.opsGridCompact)}>
        <ProofQueuePanel overview={overview} />
        <SystemRail overview={overview} />
      </section>

      <section className={styles.lowerGrid}>
        <FlowTabsShowcase overview={overview} defaultFlow="get-ready" />
        <ActivityFeed activity={overview.activity} />
      </section>
    </div>
  );
}

function overviewMetrics(overview: AdminOverview): MetricTileItem[] {
  const readyModules = modules.filter((item) => item.status === "ready" || item.status === "active").length;
  const needsProof = missionStudios.filter((studio) => ["needs-proof", "blocked", "watch"].includes(studio.status)).length;
  const armedRoutes = overview.workflows.filter((workflow) => workflow.state === "ok").length;
  const doctorWarnings = overview.safetySignals.filter((signal) => signal.state !== "ok").length;
  const eventsWorkflow = overview.workflows.find((workflow) => workflow.id === "events");
  const translationWorkflow = overview.workflows.find((workflow) => workflow.id === "translate");

  return [
    { label: "Modules live", value: String(readyModules), state: readyModules > 0 ? "ready" : "watch" },
    { label: "Needs proof", value: String(needsProof), state: needsProof > 0 ? "needs-proof" : "ready" },
    { label: "Webhook routes", value: String(armedRoutes), state: armedRoutes > 0 ? "ready" : "watch" },
    { label: "Events", value: eventsWorkflow?.state === "ok" ? "OK" : "Proof", state: toReadiness(eventsWorkflow?.state ?? "warn") },
    { label: "Mirror targets", value: compactMetricValue(translationWorkflow?.metric), state: toReadiness(translationWorkflow?.state ?? "warn") },
    { label: "Doctor warnings", value: String(doctorWarnings), state: doctorWarnings > 0 ? "needs-proof" : "ready" },
  ];
}

function compactMetricValue(metric?: string) {
  const match = metric?.match(/\d+/);
  return match?.[0] ?? "Proof";
}

function overviewRailItems(overview: AdminOverview): ProofItem[] {
  const proofItems = proofQueue
    .filter((item) => item.state !== "ready")
    .slice(0, 3)
    .map((item) => ({
      label: item.label,
      detail: item.detail,
      state: item.state,
      href: item.href,
    }));

  return [
    {
      label: "Live Discord",
      detail: overview.writeMode === "live" ? "Live publishing is armed for explicit actions." : "Publishing stays protected until Set live.",
      state: overview.writeMode === "live" ? "ready" : "test-mode",
    },
    {
      label: "Rust API",
      detail: overview.apiMode === "rust" ? "The admin console is reading live Rust data." : "Fallback data is visible until Rust responds.",
      state: overview.apiMode === "rust" ? "ready" : "needs-proof",
    },
    ...proofItems,
  ];
}

function ownerWorkflowCards() {
  const events = findStudioById("events");
  const translation = findStudioById("translation");
  const welcome = findStudioById("welcome");
  const tickets = findStudioById("tickets");
  const guide = findModule("guide");
  const settings = findModule("settings");
  return [
    guide
      ? {
          title: "Launch",
          description: "Run setup, sync Discord context, and clear Doctor checks.",
          href: guide.href,
          icon: guide.icon,
          state: guide.status,
          actionLabel: "Open",
        }
      : null,
    events
      ? {
          title: "Events Studio",
          description: events.primaryFact,
          href: studioWorkspaceHref(events),
          icon: studioIcons[events.theme],
          state: events.status,
          actionLabel: "Build",
        }
      : null,
    translation
      ? {
          title: "Translation Mesh",
          description: translation.primaryFact,
          href: studioWorkspaceHref(translation),
          icon: studioIcons[translation.theme],
          state: translation.status,
          actionLabel: "Map",
        }
      : null,
    welcome
      ? {
          title: "Welcome Studio",
          description: welcome.primaryFact,
          href: studioWorkspaceHref(welcome),
          icon: studioIcons[welcome.theme],
          state: welcome.status,
          actionLabel: "Preview",
        }
      : null,
    tickets
      ? {
          title: "Tickets Studio",
          description: tickets.primaryFact,
          href: studioWorkspaceHref(tickets),
          icon: studioIcons[tickets.theme],
          state: tickets.status,
          actionLabel: "Design",
        }
      : null,
    settings
      ? {
          title: "Settings",
          description: "Owner access, publishing mode, privacy, and operating controls.",
          href: settings.href,
          icon: settings.icon,
          state: settings.status,
          actionLabel: "Review",
        }
      : null,
  ].filter(Boolean) as Array<{
    title: string;
    description: string;
    href: string;
    icon: LucideIcon;
    state: ModuleItem["status"];
    actionLabel: string;
  }>;
}

export function ModuleLaunchGrid({ overview }: { overview: AdminOverview }) {
  const hubModules = moduleHubIds
    .map((id) => findModule(id))
    .filter(Boolean) as ModuleItem[];
  return (
    <section className={styles.launchPanel}>
      <div className="panel-heading">
        <div>
          <p className="context-label">Module Hub</p>
          <h2>Add a module, then tune it in its studio.</h2>
        </div>
        <ModuleDrawer overview={overview} trigger="button" />
      </div>
      <div className={styles.launchGrid}>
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
    <article className={cn(styles.launchCard, statusClass(item.status))}>
      <div className={styles.launchTop}>
        <span className={cn("module-icon", statusClass(item.status))}>
          <Icon />
        </span>
        <StatusPill state={item.status}>{statusLabel(item.status)}</StatusPill>
      </div>
      <div className={styles.launchCopy}>
        <small>{item.category}</small>
        <h3>{item.title}</h3>
        <p>{item.benefit}</p>
      </div>
      <div className={styles.launchActions}>
        <Button asChild size="sm" variant={item.status === "planning" ? "outline" : "default"}>
          <Link href={item.href}>{item.status === "planning" ? "Add module" : "Open module"}</Link>
        </Button>
        {studio ? (
          <Button asChild size="sm" variant="outline">
            <Link href={studioWorkspaceHref(studio)}>Studio</Link>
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
    <section className={styles.shelfPanel}>
      <div className="panel-heading">
        <div>
          <p className="context-label">Studios</p>
          <h2>Focused edit spaces.</h2>
        </div>
        <Button asChild variant="outline" size="sm">
          <Link href="/admin/modules">All studios</Link>
        </Button>
      </div>
      <div className={styles.shelfList}>
        {studios.map((studio) => {
          const Icon = studioIcons[studio.theme];
          return (
            <Link href={studioWorkspaceHref(studio)} className={cn(styles.shelfRow, statusClass(studio.status))} key={studio.id}>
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
    <section className={cn(styles.panel, styles.proofQueuePanel)}>
      <div className="panel-heading">
        <div>
          <p className="context-label">Proof Queue</p>
          <h2>Fastest safe path to live confidence.</h2>
        </div>
        <StatusPill state={overview.writeMode === "live" ? "ready" : "test-mode"}>
          {overview.writeMode === "live" ? "Live Discord" : "Test mode"}
        </StatusPill>
      </div>
      <ScrollArea className={styles.proofScroll}>
        <div className={styles.proofQueue}>
          {proofQueue.map((item, index) => (
            <Link href={item.href} className={cn(styles.proofCard, statusClass(item.state))} key={item.id}>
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
    <section className={cn(styles.panel, styles.systemRail)}>
      <div className={styles.railMeter}>
        <span>Launch confidence</span>
        <strong>{launchProgress()}%</strong>
        <Progress value={launchProgress()} />
      </div>
      <div className={styles.railList}>
        {overview.safetySignals.slice(0, 4).map((signal) => (
          <div className={styles.railRow} key={signal.label}>
            <StatusIcon state={toReadiness(signal.state)} />
            <span>
              <strong>{signal.label}</strong>
              <small>{signal.detail}</small>
            </span>
          </div>
        ))}
      </div>
      <div className={styles.railBackup}>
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
    <section className={styles.activityFeed}>
      <div className="panel-heading">
        <div>
          <p className="context-label">Activity</p>
          <h2>Recent proof and warnings</h2>
        </div>
        <ActivityIcon />
      </div>
      <div className={styles.activityList}>
        {activity.map((event) => (
          <div className={styles.activityRow} key={event.id}>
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
