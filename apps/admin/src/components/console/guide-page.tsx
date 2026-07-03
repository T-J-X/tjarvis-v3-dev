import Link from "next/link";
import { AlertTriangleIcon, ArrowRightIcon, ListChecksIcon } from "lucide-react";

import type { AdminOverview } from "@/lib/admin-types";
import { Button } from "@/components/ui/button";
import { launchSteps, modules } from "@/components/data/modules-data";
import { findModule } from "@/components/data/route-helpers";
import { ModuleDockLink } from "@/components/modules/module-card";
import { StatusIcon, StatusPill, statusClass, statusLabel } from "@/components/shared/status";

export function GuidePage({ overview }: { overview: AdminOverview }) {
  return (
    <div className="page-stack">
      <section className="launch-desk">
        <div>
          <p className="context-label">Launch TJARVIS</p>
          <h2>Get the test server ready without hunting through settings.</h2>
          <p>
            Start with the safe path: run Doctor, open the blocked module, preview the output,
            then publish one controlled Discord proof.
          </p>
        </div>
        <div className="launch-desk-actions">
          <Button asChild>
            <Link href="/admin/doctor">
              Run Doctor
              <ArrowRightIcon data-icon="inline-end" />
            </Link>
          </Button>
          <Button asChild variant="outline">
            <Link href="/admin/modules">Open Modules</Link>
          </Button>
        </div>
      </section>
      <FastPath />
      <section className="guide-grid">
        <LaunchChecklist />
        <TranslationFeature />
      </section>
      <section className="guide-grid">
        <NeedsAttention overview={overview} />
        <ModuleManual />
      </section>
    </div>
  );
}

export function FastPath() {
  return (
    <section className="fast-path">
      <div className="section-mini-head">
        <p className="context-label">Fast Path</p>
        <h2>Launch without guessing the next step.</h2>
      </div>
      <ol>
        {launchSteps.map((step, index) => (
          <li className={statusClass(step.state)} key={step.label}>
            <span>{index + 1}</span>
            <strong>{step.label}</strong>
            <small>{step.detail}</small>
          </li>
        ))}
      </ol>
    </section>
  );
}

export function TranslationFeature() {
  const translation = findModule("translation")!;
  return (
    <article className="feature-panel translation-panel">
      <div className="panel-heading">
        <div>
          <p className="context-label">Flagship Workflow</p>
          <h2>Translation Mesh</h2>
        </div>
        <StatusPill state={translation.status}>{statusLabel(translation.status)}</StatusPill>
      </div>
      <p>
        Link language channels, preserve speaker identity, mirror reactions, and inspect every
        delivery before broad live rollout.
      </p>
      <div className="mesh-map" aria-hidden="true">
        <span>EN</span>
        <i />
        <span>FR</span>
        <i />
        <span>DE</span>
      </div>
      <div className="feature-metrics">
        <div>
          <strong>2</strong>
          <small>mesh channels</small>
        </div>
        <div>
          <strong>50</strong>
          <small>provider languages</small>
        </div>
        <div>
          <strong>Test mode</strong>
          <small>current proof mode</small>
        </div>
      </div>
      <Button asChild variant="outline">
        <Link href="/admin/translation">Open Translation Mesh</Link>
      </Button>
    </article>
  );
}

export function LaunchChecklist() {
  const checklist = [
    ["Discord OAuth configured", "ready"],
    ["Guild cache synced", "ready"],
    ["RBAC owner access visible", "ready"],
    ["Doctor warnings reviewed", "watch"],
    ["Target webhooks healthy", "watch"],
    ["Test-guild live proof complete", "needs-proof"],
  ] as const;
  return (
    <section className="checklist-panel">
      <div className="panel-heading">
        <div>
          <p className="context-label">Launch Checklist</p>
          <h2>Readiness before publishing</h2>
        </div>
        <ListChecksIcon />
      </div>
      <ul className="checklist">
        {checklist.map(([label, state]) => (
          <li className={statusClass(state)} key={label}>
            <StatusIcon state={state} />
            <span>{label}</span>
          </li>
        ))}
      </ul>
    </section>
  );
}

export function NeedsAttention({ overview }: { overview: AdminOverview }) {
  return (
    <section className="attention-panel">
      <div className="panel-heading">
        <div>
          <p className="context-label">What Needs Attention</p>
          <h2>Do these before claiming parity.</h2>
        </div>
        <AlertTriangleIcon />
      </div>
      <div className="attention-list">
        <AttentionItem moduleId="polls" />
        <AttentionItem moduleId="translation" />
        <AttentionItem moduleId="automod" />
      </div>
      <p>{overview.writeMode === "live" ? "Live Discord is armed. Keep proofs narrow." : "Test mode is active, so this screen is safe to use while finishing the workflow."}</p>
    </section>
  );
}

export function AttentionItem({ moduleId }: { moduleId: string }) {
  const item = findModule(moduleId)!;
  return (
    <Link href={item.href} className="attention-item">
      <StatusIcon state={item.status} />
      <span>
        <strong>{item.title}</strong>
        <small>{item.next}</small>
      </span>
    </Link>
  );
}

export function ModuleManual() {
  return (
    <section className="manual-panel">
      <div className="panel-heading">
        <div>
          <p className="context-label">Module Manual</p>
          <h2>Shortcuts for daily owner work</h2>
        </div>
        <Button asChild variant="outline" size="sm">
          <Link href="/admin/modules">Open Directory</Link>
        </Button>
      </div>
      <div className="manual-list">
        {modules.slice(4, 12).map((item) => (
          <ModuleDockLink item={item} key={item.id} onSelect={() => undefined} />
        ))}
      </div>
    </section>
  );
}
