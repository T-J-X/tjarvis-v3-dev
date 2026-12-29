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
      <div className={styles.heroTop} data-console-banner>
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
  id,
  title,
  description,
  state,
  children,
  actions,
  className,
}: {
  id?: string;
  title: string;
  description?: string;
  state?: ReadinessState;
  children: React.ReactNode;
  actions?: React.ReactNode;
  className?: string;
}) {
  return (
    <section
      id={id}
      aria-label={id ? title : undefined}
      tabIndex={id ? -1 : undefined}
      className={cn(styles.glassPanel, className)}
    >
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
        {state !== "test-mode" && <StatusPill state={state}>{statusLabel(state)}</StatusPill>}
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
        {state !== "test-mode" && <StatusPill state={state}>{statusLabel(state)}</StatusPill>}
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
  sourceChannelId,
  sourceLanguage,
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
  sourceChannelId?: string;
  sourceLanguage: string;
  activeRouteId?: string | null;
  totalPages?: number;
  currentPage?: number;
  onPageChange?: (page: number) => void;
  onNodeSelect?: (node: MeshNode) => void;
  onRouteSelect?: (route: MeshRoute) => void;
}) {
  const nodesById = new Map(nodes.map((node) => [node.id, node]));
  // Only a short, single row has room for distinct links. Other maps use the
  // same channel and route controls in normal flow, even with repeated languages.
  const singleRow = nodes.length > 1 && nodes.length <= 3 && nodes.every((node) => node.y === 50);
  const channels = singleRow ? [...nodes].sort((a, b) => a.x - b.x) : nodes;

  return (
    <section className={styles.meshMap} aria-label="Translation mesh route map">
      <div className={styles.panelHead}>
        <div>
          <h3>{title}</h3>
          <p>{nodes.length ? "Choose a channel to set the route source." : "Choose channels below to preview the route."}</p>
        </div>
        <div className={styles.mapControls}>
          {totalPages > 1 && (
            <div className={styles.mapPager}>
              <button
                type="button"
                aria-label="Previous mesh"
                onClick={() => onPageChange?.(currentPage > 0 ? currentPage - 1 : totalPages - 1)}
              >
                &larr;
              </button>
              <span className="px-2">{currentPage + 1} / {totalPages}</span>
              <button
                type="button"
                aria-label="Next mesh"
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
      <div className={styles.meshCanvas} data-single-row={singleRow}>
        <svg className={styles.meshSvg} viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
          {singleRow && routes.map((route) => {
            const from = nodesById.get(route.from);
            const to = nodesById.get(route.to);
            if (!from || !to) {
              return null;
            }
            const path = nodes.length === 3 && Math.abs(from.x - to.x) === 60
              ? `M ${from.x} 42 Q 50 -28 ${to.x} 42`
              : `M ${from.x} 50 H ${to.x}`;
            return (
              <g
                className={cn(styles.meshRoute, meshRouteStateClass(route.state))}
                data-active={route.id === activeRouteId}
                key={route.id}
                onClick={() => onRouteSelect?.(route)}
              >
                <path d={path} />
                <path d={path} />
              </g>
            );
          })}
        </svg>
        {channels.map((node) => (
          <button
            className={cn(styles.meshNode, meshRouteStateClass(node.state ?? "test"))}
            key={node.id}
            aria-pressed={sourceChannelId === node.id && sourceLanguage === node.language}
            type="button"
            onClick={() => onNodeSelect?.(node)}
          >
            <b>{formatMeshLanguage(node.language)}</b>
            <strong>{node.label}</strong>
            {node.detail !== title && <small>{node.detail}</small>}
          </button>
        ))}
      </div>
      {routes.length > 0 && (
        <div className={styles.routeLegend} role="group" aria-label="Translation routes">
          {routes.map((route) => {
            const from = nodesById.get(route.from)?.label ?? route.from;
            const to = nodesById.get(route.to)?.label ?? route.to;
            const direction = route.label.includes("<->") ? "↔" : "→";
            const description = `${from} ${direction} ${to}, ${route.state}`;
            return (
              <button
                key={route.id}
                className={meshRouteStateClass(route.state)}
                type="button"
                aria-pressed={activeRouteId === route.id}
                title={description}
                onClick={() => onRouteSelect?.(route)}
              >
                {route.label.replace(/<?->/, direction) || "Route"}
                <span className="sr-only"> {description}</span>
              </button>
            );
          })}
        </div>
      )}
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
