"use client";

import Link from "next/link";
import type * as React from "react";
import { ArrowDownIcon, ChevronRightIcon, type LucideIcon } from "lucide-react";

import { Button } from "@/components/ui/button";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { StatusIcon, StatusPill, statusClass, statusLabel, type ReadinessState } from "@/components/shared/status";
import { cn } from "@/lib/utils";

import glass from "@/components/shell/navigation-glass.module.css";
import styles from "./dashboard-kit.module.css";

export type MetricTileItem = {
  label: string;
  value: string;
  state?: ReadinessState;
};

export type ProofItem = {
  label: string;
  detail: string;
  state: ReadinessState;
  href?: string;
};

export type StudioStep = {
  id: string;
  label: string;
  detail: string;
};

export type MeshNode = {
  id: string;
  label: string;
  detail: string;
  language: string;
  x: number;
  y: number;
  state?: MeshRouteState;
};

export type MeshRouteState = "live" | "test" | "needs-proof" | "failed" | "paused";

export type MeshRoute = {
  id: string;
  from: string;
  to: string;
  label: string;
  state: MeshRouteState;
};

export function OverviewHero({
  title,
  summary,
  score,
  metrics,
}: {
  title: string;
  summary: string;
  score: number | null;
  metrics: MetricTileItem[];
}) {
  return (
    <section className={styles.heroCard} aria-labelledby="readiness-heading">
      <div className={styles.heroTop}>
        <div className={styles.headingRow}>
          <span>Launch Readiness</span>
          <div className={styles.progress} role="progressbar" aria-label="Launch checks passed"
            aria-valuenow={score ?? undefined} aria-valuetext={score === null ? "Unavailable" : undefined}>
            <span>{score === null ? "Unavailable" : `${score}% passed`}</span>
            {score !== null && <span className={styles.track} aria-hidden="true">
              <span style={{ width: `${score}%` }} />
            </span>}
          </div>
        </div>
        <div className={styles.heroCopy}>
          <h2 id="readiness-heading">{title}</h2>
          <p>{summary}</p>
        </div>
        <div className={styles.heroActions}>
          <Button asChild>
            <a href="#launch-checks">Review checks <ArrowDownIcon aria-hidden="true" /></a>
          </Button>
          <Button asChild variant="outline">
            <Link href="/admin/doctor">Run Doctor</Link>
          </Button>
        </div>
      </div>
      <div className={glass.seam} aria-hidden="true" />
      <aside className={styles.metricGrid} aria-label="TJARVIS readiness">
        {metrics.map((metric) => (
          <div className={styles.measure} key={metric.label}>
            <small>{metric.label}</small>
            <b>{metric.value}</b>
            <span>
              <StatusIcon state={metric.state ?? "planning"} />
              <span className="sr-only">{metric.value === "—" ? "Unavailable" : statusLabel(metric.state ?? "planning")}</span>
            </span>
          </div>
        ))}
      </aside>
    </section>
  );
}

export function MetricTile({ label, value, state = "ready" }: MetricTileItem) {
  return (
    <span className={cn(styles.metricTile, statusClass(state))}>
      <StatusIcon state={state} />
      <b>{value}</b>
      <small>{label}</small>
    </span>
  );
}

export function RightStatusRail({
  title,
  state,
  items,
  action,
}: {
  title: string;
  state: ReadinessState;
  items: ProofItem[];
  action?: { label: string; href: string };
}) {
  return (
    <aside className={styles.rightRail}>
      <div className={styles.railHead}>
        <h2>{title}</h2>
        <StatusPill state={state}>{state === "blocked" ? "Blocked" : statusLabel(state)}</StatusPill>
      </div>
      <div className={styles.railList}>
        {items.map((item) => (
          <ProofChecklistItem item={item} key={item.label} />
        ))}
      </div>
      {action ? (
        <Button asChild variant="outline">
          <Link href={action.href}>{action.label}</Link>
        </Button>
      ) : null}
    </aside>
  );
}

export function GlassPanel({
  title,
  description,
  state,
  children,
  actions,
  className,
}: {
  title: string;
  description?: string;
  state?: ReadinessState;
  children: React.ReactNode;
  actions?: React.ReactNode;
  className?: string;
}) {
  return (
    <section className={cn(styles.glassPanel, className)}>
      <div className={styles.panelHead}>
        <div>
          <h3>{title}</h3>
          {description ? <p>{description}</p> : null}
        </div>
        {state ? <StatusPill state={state}>{statusLabel(state)}</StatusPill> : actions}
      </div>
      {children}
      {state && actions ? <div className={styles.panelActions}>{actions}</div> : null}
    </section>
  );
}

export function WorkflowCard({
  title,
  description,
  href,
  icon: Icon,
  state,
  actionLabel = "Open",
}: {
  title: string;
  description: string;
  href: string;
  icon: LucideIcon;
  state: ReadinessState;
  actionLabel?: string;
}) {
  return (
    <Link className={cn(styles.workflowCard, statusClass(state))} href={href}>
      <span className={cn(styles.workflowIcon, statusClass(state))}>
        <Icon />
      </span>
      <div>
        <strong>{title}</strong>
        <p>{description}</p>
      </div>
      <span className={styles.workflowAction}>
        <span className="sr-only">{actionLabel} · {state === "planning" ? "No check" : statusLabel(state)}</span>
        <ChevronRightIcon aria-hidden="true" />
      </span>
    </Link>
  );
}

export function StudioStepper({
  steps,
  value,
  onValueChange,
}: {
  steps: StudioStep[];
  value: string;
  onValueChange: (value: string) => void;
}) {
  return (
    <ToggleGroup
      type="single"
      variant="outline"
      className={styles.stepper}
      value={value}
      onValueChange={(nextValue) => {
        if (nextValue) {
          onValueChange(nextValue);
        }
      }}
      aria-label="Studio workflow step"
    >
      {steps.map((step, index) => (
        <ToggleGroupItem value={step.id} key={step.id}>
          <span className={styles.stepContent}>
            <b>{index + 1}. {step.label}</b>
            <small>{step.detail}</small>
          </span>
        </ToggleGroupItem>
      ))}
    </ToggleGroup>
  );
}

export function ProofChecklist({ items }: { items: ProofItem[] }) {
  return (
    <div className={styles.proofList}>
      {items.map((item) => (
        <ProofChecklistItem item={item} key={item.label} />
      ))}
    </div>
  );
}

function ProofChecklistItem({ item }: { item: ProofItem }) {
  const content = (
    <>
      <StatusIcon state={item.state} />
      <span>
        <strong>{item.label}</strong>
        <p>{item.detail}</p>
      </span>
      <StatusPill state={item.state}>{item.state === "blocked" ? "Blocked" : statusLabel(item.state)}</StatusPill>
    </>
  );

  if (item.href) {
    return (
      <Link href={item.href} className={styles.proofCard}>
        {content}
      </Link>
    );
  }

  return <article className={styles.proofCard}>{content}</article>;
}

export function LiveDiscordCard({
  title,
  detail,
  state,
  indicators,
}: {
  title: string;
  detail: string;
  state: ReadinessState;
  indicators: Array<{ id: string; label: string; state: ReadinessState }>;
}) {
  return (
    <section className={styles.liveCard}>
      <div className={styles.railHead}>
        <h3>{title}</h3>
        <StatusPill state={state}>{statusLabel(state)}</StatusPill>
      </div>
      <p>{detail}</p>
      <div className={styles.liveIndicators} role="list" aria-label={`${title} checks`}>
        {indicators.map((item) => (
          <span role="listitem" key={item.id}>
            <i className={cn("status-icon", statusClass(item.state))} aria-hidden="true" />
            {item.label}
          </span>
        ))}
      </div>
    </section>
  );
}

export function DiscordPreviewCard({
  eyebrow = "Discord preview",
  author = "TJARVIS",
  avatar = "TJ",
  title,
  body,
  meta = [],
  state = "test-mode",
}: {
  eyebrow?: string;
  author?: string;
  avatar?: string;
  title: string;
  body: string;
  meta?: string[];
  state?: ReadinessState;
}) {
  return (
    <section className={cn(styles.discordPreview, statusClass(state))} aria-label={eyebrow}>
      <div className={styles.discordChrome}>
        <span>{eyebrow}</span>
        <StatusPill state={state}>{statusLabel(state)}</StatusPill>
      </div>
      <div className={styles.discordMessage}>
        <span className={styles.discordAvatar}>{avatar}</span>
        <div>
          <strong>{author}</strong>
          <p><b>{title}</b></p>
          <p>{body}</p>
          {meta.length > 0 ? (
            <div className={styles.discordMeta}>
              {meta.map((item) => (
                <span key={item}>{item}</span>
              ))}
            </div>
          ) : null}
        </div>
      </div>
    </section>
  );
}

export function TranslationMeshMap({
  title = "Translation Mesh",
  nodes,
  routes,
  activeRouteId,
  totalPages = 1,
  currentPage = 0,
  onPageChange,
  onNodeSelect,
  onRouteSelect,
}: {
  title?: string;
  nodes: MeshNode[];
  routes: MeshRoute[];
  activeRouteId?: string | null;
  totalPages?: number;
  currentPage?: number;
  onPageChange?: (page: number) => void;
  onNodeSelect?: (node: MeshNode) => void;
  onRouteSelect?: (route: MeshRoute) => void;
}) {
  const nodesById = new Map(nodes.map((node) => [node.id, node]));

  return (
    <section className={styles.meshMap} aria-label="Translation mesh route map">
      <div className={styles.panelHead}>
        <div>
          <h3>{title}</h3>
          <p>Saved channels and routes from TJARVIS, shown as the owner will reason about them.</p>
        </div>
        <div className="flex items-center gap-4">
          {totalPages > 1 && (
            <div className="flex items-center gap-1 text-sm bg-muted/50 rounded-lg p-1">
              <button 
                type="button" 
                className="hover:bg-background rounded p-1"
                onClick={() => onPageChange?.(currentPage > 0 ? currentPage - 1 : totalPages - 1)}
              >
                &larr;
              </button>
              <span className="px-2">{currentPage + 1} / {totalPages}</span>
              <button 
                type="button" 
                className="hover:bg-background rounded p-1"
                onClick={() => onPageChange?.((currentPage + 1) % totalPages)}
              >
                &rarr;
              </button>
            </div>
          )}
          <StatusPill state={routes.some((route) => route.state === "live") ? "ready" : "needs-proof"}>
            {routes.length} route{routes.length === 1 ? "" : "s"}
          </StatusPill>
        </div>
      </div>
      <div className={styles.meshCanvas}>
        <svg className={styles.meshSvg} viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
          {routes.map((route) => {
            const from = nodesById.get(route.from);
            const to = nodesById.get(route.to);
            if (!from || !to) {
              return null;
            }
            return (
              <g
                className={cn(styles.meshRoute, meshRouteStateClass(route.state))}
                data-active={route.id === activeRouteId}
                key={route.id}
                onClick={() => onRouteSelect?.(route)}
              >
                <line x1={from.x} y1={from.y} x2={to.x} y2={to.y} />
                <line x1={from.x} y1={from.y} x2={to.x} y2={to.y} />
              </g>
            );
          })}
        </svg>
        {nodes.map((node) => (
          <button
            className={cn(styles.meshNode, meshRouteStateClass(node.state ?? "test"))}
            key={node.id}
            style={{ left: `${node.x}%`, top: `${node.y}%` }}
            type="button"
            onClick={() => onNodeSelect?.(node)}
          >
            <b>{formatMeshLanguage(node.language)}</b>
            <strong>{node.label}</strong>
            <small>{node.detail}</small>
          </button>
        ))}
      </div>
      <div className={styles.routeLegend}>
        {routes.slice(0, 6).map((route) => (
          <span className={meshRouteStateClass(route.state)} key={route.id}>
            {route.label || "Route"}
          </span>
        ))}
      </div>
    </section>
  );
}

function meshRouteStateClass(state: MeshRouteState) {
  return {
    live: styles.stateLive,
    test: styles.stateTest,
    "needs-proof": styles.stateNeedsProof,
    failed: styles.stateFailed,
    paused: styles.statePaused,
  }[state];
}

function formatMeshLanguage(language: string) {
  return (language || "N/A").toUpperCase();
}
