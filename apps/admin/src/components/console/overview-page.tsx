import Link from "next/link";
import { motion } from "framer-motion";
import { ActivityIcon, ArrowRightIcon, DatabaseIcon, UserPlusIcon, type LucideIcon } from "lucide-react";

import type { ActivityEvent, AdminOverview } from "@/lib/admin-types";
import { Button } from "@/components/ui/button";
import { Progress } from "@/components/ui/progress";
import { ScrollArea } from "@/components/ui/scroll-area";
import { moduleHubIds, studioHubIds, studioIcons, type MissionStudio, type ModuleItem } from "@/components/data/modules-data";
import { findModule, findStudioById, findStudioForRoute, normalizeRoute, studioWorkspaceHref } from "@/components/data/route-helpers";
import { launchProgress, launchSummary, overviewMetrics, overviewNote, routeCheck, safetyHref } from "./overview-readiness";
import { FlowTabsShowcase } from "@/components/console/flow-panel";
import { ModuleDrawer } from "@/components/shell/module-drawer";
import { StatusIcon, StatusPill, statusClass, statusLabel, toReadiness } from "@/components/shared/status";
import { OverviewHero, RightStatusRail, WorkflowCard, type ProofItem } from "@/components/dashboard/dashboard-kit";
import { cn } from "@/lib/utils";
import styles from "./overview-page.module.css";

import { useApiHealth, usePublishingStatus } from "@/components/shared/api-health-provider";

export function OverviewPage({ overview }: { overview: AdminOverview }) {
  const health = useApiHealth();
  const heroMetrics = overviewMetrics(overview);
  const railItems = overviewRailItems(overview, health);

  const { title, summary } = launchSummary(overview, health.status !== "healthy");

  return (
    <div className={styles.workspace}>
      <OverviewHero
        title={title}
        summary={summary}
        score={launchProgress(overview)}
        metrics={heroMetrics}
      />

      <section className={styles.commandGrid}>
        <section className={styles.workflowPanel}>
          <div className={styles.quickHeading}>
            <h2>Quick Access</h2>
            <ModuleDrawer overview={overview} trigger="button" />
          </div>
          <div className={styles.workflowGrid}>
            {ownerWorkflowCards(overview).map((item) => (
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
          title={railItems.every((item) => item.state === "ready") ? "Server Status" : "Safety Alerts"}
          state={railItems.some((item) => item.state === "blocked") ? "blocked" : railItems.some((item) => item.state === "needs-proof") ? "needs-proof" : "ready"}
          items={railItems}
          action={{ label: "Publishing settings", href: "/admin/publishing" }}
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

function overviewRailItems(overview: AdminOverview, health: import("@/components/shared/api-health-provider").ApiHealthState): ProofItem[] {
  const proofItems = overview.safetySignals
    .filter((item) => item.state !== "ok")
    .slice(0, 3)
    .map((item) => ({
      label: item.label,
      detail: overviewNote(item.detail),
      state: (item.state === "blocked" ? "blocked" : "needs-proof") as import("@/components/shared/status").ReadinessState,
      href: safetyHref(item.label),
    }));

  if (health.status === "healthy" && !overview.safetySignals.length) {
    return [{ label: "Safety checks", detail: "No results reported for this server.", state: "needs-proof" }];
  }
  if (health.status === "healthy" && proofItems.length) return proofItems;
  return [
    {
      label: "Rust API",
      detail: health.status === "healthy" ? "Connected to this server." : "Showing the last available data.",
      state: health.status === "healthy" ? "ready" : "needs-proof",
    },
    ...proofItems,
  ];
}

function ownerWorkflowCards(overview: AdminOverview) {
  const workflowState = (href: string) => {
    const check = routeCheck(overview, href);
    return check ? toReadiness(check.state) : "planning";
  };
  const events = findStudioById("events");
  const translation = findStudioById("translation");
  const welcome = findStudioById("welcome");
  const tickets = findStudioById("tickets");
  const guide = findModule("guide");
  const settings = findModule("settings");
  return [
    guide
      ? {
          title: "Launch Guide",
          description: "Review setup and permissions",
          href: guide.href,
          icon: guide.icon,
          state: launchProgress(overview) === 100 ? "ready" : overview.launchGates.length ? "watch" : "planning",
          actionLabel: "Open",
        }
      : null,
    events
      ? {
          title: "Events Studio",
          description: "Schedule events and reminders",
          href: studioWorkspaceHref(events),
          icon: studioIcons[events.theme],
          state: workflowState(events.href),
          actionLabel: "Build",
        }
      : null,
    translation
      ? {
          title: "Translation Mesh",
          description: "Connect language channels",
          href: studioWorkspaceHref(translation),
          icon: studioIcons[translation.theme],
          state: workflowState(translation.href),
          actionLabel: "Map",
        }
      : null,
    welcome
      ? {
          title: "Welcome Studio",
          description: "Set up greetings and roles",
          href: studioWorkspaceHref(welcome),
          icon: UserPlusIcon,
          state: workflowState(welcome.href),
          actionLabel: "Preview",
        }
      : null,
    tickets
      ? {
          title: "Tickets Studio",
          description: "Manage support requests",
          href: studioWorkspaceHref(tickets),
          icon: studioIcons[tickets.theme],
          state: workflowState(tickets.href),
          actionLabel: "Design",
        }
      : null,
    settings
      ? {
          title: "Settings",
          description: "Manage access and roles",
          href: settings.href,
          icon: settings.icon,
          state: workflowState(settings.href),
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
  const publishing = usePublishingStatus();
  const proofQueue = overview.launchGates.map((gate) => ({ ...gate, state: toReadiness(gate.state) }));
  return (
    <section id="launch-checks" tabIndex={-1} className={cn(styles.panel, styles.proofQueuePanel)}>
      <div className="panel-heading">
        <div>
          <p className="context-label">Proof Queue</p>
          <h2>Launch Checks</h2>
        </div>
        <StatusPill state={publishing.state}>
          {publishing.label}
        </StatusPill>
      </div>
      <ScrollArea className={styles.proofScroll}>
        <div className={styles.proofQueue}>
          {!proofQueue.length && <p>Launch checks are unavailable.</p>}
          {proofQueue.map((item, index) => (
            <Link href={item.href} className={cn(styles.proofCard, statusClass(item.state))} key={item.id}>
              <b>{String(index + 1).padStart(2, "0")}</b>
              <span>
                <strong>{item.label}</strong>
                <small>{overviewNote(item.detail)}</small>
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
  const score = launchProgress(overview);
  return (
    <section className={cn(styles.panel, styles.systemRail)}>
      <div className={styles.railMeter}>
        <span>Launch checks passed</span>
        <strong>{score === null ? "—" : `${score}%`}</strong>
        <Progress value={score} aria-label="Launch checks passed" />
      </div>
      <div className={styles.railList}>
        {overview.safetySignals.slice(0, 4).map((signal) => (
          <div className={styles.railRow} key={signal.label}>
            <StatusIcon state={toReadiness(signal.state)} />
            <span>
              <strong>{signal.label}</strong>
              <small>{overviewNote(signal.detail)}</small>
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
          <h2>Recent Activity</h2>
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
