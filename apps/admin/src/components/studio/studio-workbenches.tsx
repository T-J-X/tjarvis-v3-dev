import type { AdminSession } from "@/lib/admin-auth";
import type { AdminOverview } from "@/lib/admin-types";
import type { MissionStudio } from "@/components/data/modules-data";
import { StatusIcon, toReadiness } from "@/components/shared/status";
import {
  EventsCalendarPreview,
  EventsCalendarProof,
  EventsCalendarWorkbench,
} from "@/components/studio/events-workbench";
import {
  TranslationMeshPreview,
  TranslationMeshProof,
  TranslationMeshWorkbench,
} from "@/components/studio/translation-workbench";

export function renderStudioWorkbench(studio: MissionStudio, overview: AdminOverview, session: AdminSession) {
  if (studio.theme === "translation") {
    return <TranslationMeshWorkbench overview={overview} />;
  }
  if (studio.theme === "calendar") {
    return <EventsCalendarWorkbench overview={overview} session={session} />;
  }
  if (studio.theme === "lifecycle") {
    return (
      <div className="lifecycle-workbench">
        {studio.stages.map((stage, index) => (
          <span className={index < 3 ? "is-done" : "is-blocked"} key={stage}>
            <b>{stage}</b>
            <small>{index < 3 ? "DB and dry-run path" : "needs live publish proof"}</small>
          </span>
        ))}
      </div>
    );
  }
  if (studio.theme === "intake") {
    return (
      <div className="ticket-workbench">
        {["Intake form", "Staff queue", "Private room", "Transcript"].map((column, index) => (
          <span key={column}>
            <b>{column}</b>
            <small>{index < 2 ? "ready to preview" : "executor proof needed"}</small>
          </span>
        ))}
      </div>
    );
  }
  if (studio.theme === "roles") {
    return (
      <div className="role-workbench">
        <div className="role-panel-preview">
          <strong>Role Panel Preview</strong>
          <span>Events</span>
          <span>Clips</span>
          <span>Announcements</span>
        </div>
        <div className="role-checks">
          {["Manage Roles", "Bot hierarchy", "Panel publish", "Repair flow"].map((check, index) => (
            <span key={check}><b>{check}</b><small>{index < 2 ? "preflight" : "needs proof"}</small></span>
          ))}
        </div>
      </div>
    );
  }
  if (studio.theme === "safety") {
    return (
      <div className="safety-workbench">
        <div className="simulator-card">
          <strong>Rule Simulator</strong>
          <p>Paste a risky message, preview action, then write a case only when the executor is proven.</p>
        </div>
        <div className="escalation-ladder">
          {["Detect", "Warn", "Timeout", "Case log"].map((step) => (
            <span key={step}>{step}</span>
          ))}
        </div>
      </div>
    );
  }
  if (studio.theme === "readiness") {
    return (
      <div className="readiness-workbench">
        {overview.safetySignals.map((signal) => (
          <span key={signal.label}>
            <StatusIcon state={toReadiness(signal.state)} />
            <b>{signal.label}</b>
            <small>{signal.detail}</small>
          </span>
        ))}
      </div>
    );
  }
  return (
    <div className="ops-workbench">
      {["Access", "Webhooks", "Backups", "Audit logs", "Privacy"].map((item) => (
        <span key={item}><b>{item}</b><small>quiet system control</small></span>
      ))}
    </div>
  );
}

export function renderStudioPreview(studio: MissionStudio, overview: AdminOverview, session: AdminSession) {
  if (studio.theme === "translation") {
    return <TranslationMeshPreview overview={overview} />;
  }
  if (studio.theme === "calendar") {
    return <EventsCalendarPreview overview={overview} session={session} />;
  }

  return (
    <div className="studio-stage-list">
      {studio.stages.map((stage, index) => (
        <span key={stage}>
          <b>{String(index + 1).padStart(2, "0")}</b>
          <small>{stage}</small>
        </span>
      ))}
    </div>
  );
}

export function renderStudioProof(studio: MissionStudio, overview: AdminOverview, session: AdminSession) {
  if (studio.theme === "translation") {
    return <TranslationMeshProof overview={overview} />;
  }
  if (studio.theme === "calendar") {
    return <EventsCalendarProof overview={overview} session={session} />;
  }

  return (
    <div className="flow-proof-strip">
      {studio.metrics.map((metric) => (
        <span key={metric.label}>
          <b>{metric.value}</b>
          <small>{metric.label}</small>
        </span>
      ))}
    </div>
  );
}
