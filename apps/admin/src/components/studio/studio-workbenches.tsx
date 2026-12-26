import type { AdminSession } from "@/lib/admin-auth";
import type { AdminOverview } from "@/lib/admin-types";
import type { MissionStudio } from "@/components/data/modules-data";
import { routeCheck } from "@/components/console/overview-readiness";
import { usePublishingStatus } from "@/components/shared/api-health-provider";
import { StatusIcon, StatusPill, toReadiness } from "@/components/shared/status";
import {
  CommandsPreview,
  CommandsProof,
  CommandsWorkbench,
} from "@/components/studio/commands-workbench";
import {
  EventsCalendarPreview,
  EventsCalendarProof,
  EventsCalendarWorkbench,
} from "@/components/studio/events-workbench";
import {
  OnboardingPreview,
  OnboardingProof,
  OnboardingWorkbench,
} from "@/components/studio/onboarding-workbench";
import {
  PostingIdentitiesPreview,
  PostingIdentitiesProof,
  PostingIdentitiesWorkbench,
} from "@/components/studio/posting-identities-workbench";
import {
  RolesPreview,
  RolesProof,
  RolesWorkbench,
} from "@/components/studio/roles-workbench";
import {
  TicketsPreview,
  TicketsProof,
  TicketsWorkbench,
} from "@/components/studio/tickets-workbench";
import {
  TranslationMeshPreview,
  TranslationMeshProof,
  TranslationMeshWorkbench,
} from "@/components/studio/translation-workbench";

export function renderStudioWorkbench(studio: MissionStudio, overview: AdminOverview, session: AdminSession) {
  if (studio.theme === "translation") {
    return <TranslationMeshWorkbench overview={overview} session={session} />;
  }
  if (studio.theme === "calendar") {
    return <EventsCalendarWorkbench overview={overview} session={session} />;
  }
  if (studio.theme === "identity") {
    return <PostingIdentitiesWorkbench overview={overview} session={session} />;
  }
  if (studio.id === "welcome") {
    return <OnboardingWorkbench overview={overview} session={session} />;
  }
  if (studio.id === "commands") {
    return <CommandsWorkbench overview={overview} session={session} />;
  }
  if (studio.id === "roles") {
    return <RolesWorkbench overview={overview} session={session} />;
  }
  if (studio.id === "tickets") {
    return <TicketsWorkbench overview={overview} session={session} />;
  }
  return <StudioBuilderWorkspace studio={studio} overview={overview} session={session} />;
}

export function renderStudioPreview(studio: MissionStudio, overview: AdminOverview, session: AdminSession) {
  if (studio.theme === "translation") {
    return <TranslationMeshPreview overview={overview} session={session} />;
  }
  if (studio.theme === "calendar") {
    return <EventsCalendarPreview overview={overview} session={session} />;
  }
  if (studio.theme === "identity") {
    return <PostingIdentitiesPreview overview={overview} session={session} />;
  }
  if (studio.id === "welcome") {
    return <OnboardingPreview overview={overview} session={session} />;
  }
  if (studio.id === "commands") {
    return <CommandsPreview overview={overview} session={session} />;
  }
  if (studio.id === "roles") {
    return <RolesPreview overview={overview} session={session} />;
  }
  if (studio.id === "tickets") {
    return <TicketsPreview overview={overview} session={session} />;
  }

  return <StudioBuilderPreview studio={studio} session={session} />;
}

export function renderStudioProof(studio: MissionStudio, overview: AdminOverview, session: AdminSession) {
  if (studio.theme === "translation") {
    return <TranslationMeshProof overview={overview} session={session} />;
  }
  if (studio.theme === "calendar") {
    return <EventsCalendarProof overview={overview} session={session} />;
  }
  if (studio.theme === "identity") {
    return <PostingIdentitiesProof overview={overview} session={session} />;
  }
  if (studio.id === "welcome") {
    return <OnboardingProof overview={overview} session={session} />;
  }
  if (studio.id === "commands") {
    return <CommandsProof overview={overview} session={session} />;
  }
  if (studio.id === "roles") {
    return <RolesProof overview={overview} session={session} />;
  }
  if (studio.id === "tickets") {
    return <TicketsProof overview={overview} session={session} />;
  }

  return <StudioBuilderProof studio={studio} overview={overview} session={session} />;
}

function StudioBuilderWorkspace({
  studio,
  overview,
  session,
}: {
  studio: MissionStudio;
  overview: AdminOverview;
  session: AdminSession;
}) {
  const signedIn = session.authenticated && session.guild_id === overview.guildId;
  const publishing = usePublishingStatus();
  return (
    <div className="studio-builder-workspace">
      <section className="studio-builder-panel">
        <div className="studio-builder-head">
          <div>
            <p className="context-label">Builder</p>
            <h3>{studio.title}</h3>
            <p>{studio.summary}</p>
          </div>
          <StatusPill state={signedIn ? "ready" : "needs-proof"}>
            {signedIn ? "Signed in" : "Login needed"}
          </StatusPill>
        </div>
        <div className="studio-builder-grid">
          {studio.tools.map((tool, index) => (
            <article className="studio-builder-card" key={tool}>
              <span>{String(index + 1).padStart(2, "0")}</span>
              <strong>{tool}</strong>
              <small>{publishing.label}</small>
            </article>
          ))}
        </div>
      </section>

      <section className="studio-builder-panel">
        <div className="studio-builder-head">
          <div>
            <p className="context-label">Publish Guard</p>
            <h3>Live/Test posture</h3>
            <p>{studio.proof}</p>
          </div>
          <StatusPill state={publishing.state} title={publishing.detail}>
            {publishing.label}
          </StatusPill>
        </div>
        <div className="studio-builder-steps">
          {studio.stages.map((stage, index) => (
            <span key={stage}>
              <StatusIcon state={index < 2 ? "planning" : "needs-proof"} />
              <b>{stage}</b>
              <small>{index < 2 ? "Ready to inspect" : "Use Rust proof before live output"}</small>
            </span>
          ))}
        </div>
      </section>
    </div>
  );
}

function StudioBuilderPreview({ studio, session }: { studio: MissionStudio; session: AdminSession }) {
  return (
    <div className="studio-builder-preview">
      <section>
        <p className="context-label">Builder Preview</p>
        <h3>{studio.primaryFact}</h3>
        <p>{studio.summary}</p>
      </section>
      <div className="studio-stage-list">
        {studio.stages.map((stage, index) => (
          <span key={stage}>
            <b>{String(index + 1).padStart(2, "0")}</b>
            <small>{stage}</small>
          </span>
        ))}
      </div>
      <StatusPill state={session.authenticated ? "ready" : "needs-proof"}>
        {session.authenticated ? "Signed in" : "Sign in required"}
      </StatusPill>
    </div>
  );
}

function StudioBuilderProof({
  studio,
  overview,
  session,
}: {
  studio: MissionStudio;
  overview: AdminOverview;
  session: AdminSession;
}) {
  const signedIn = session.authenticated && session.guild_id === overview.guildId;
  const publishing = usePublishingStatus();
  const check = routeCheck(overview, studio.href);
  const rows = [
    {
      label: "Admin session",
      detail: signedIn ? `${session.username ?? "Discord user"} can use this builder.` : "Discord login is required.",
      state: signedIn ? "ready" : "needs-proof",
      badge: signedIn ? "Signed in" : "Login needed",
    },
    {
      label: "Write mode",
      detail: publishing.detail,
      state: publishing.state,
      badge: publishing.label,
    },
    {
      label: "Studio status",
      detail: check?.detail || studio.proof,
      state: check ? toReadiness(check.state) : "planning",
      badge: check?.label ?? "No check",
    },
  ] as const;

  return (
    <div className="studio-builder-proof">
      {rows.map((row) => (
        <article key={row.label}>
          <StatusIcon state={row.state} />
          <div>
            <strong>{row.label}</strong>
            <p>{row.detail}</p>
          </div>
          <StatusPill state={row.state}>{row.badge}</StatusPill>
        </article>
      ))}
    </div>
  );
}
