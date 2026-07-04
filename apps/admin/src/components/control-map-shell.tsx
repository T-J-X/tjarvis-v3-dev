"use client";

import { usePathname } from "next/navigation";
import { motion } from "framer-motion";
import { useQuery } from "@tanstack/react-query";

import { getAdminOverview, getAdminSession } from "@/lib/admin-api";
import type { AdminOverview } from "@/lib/admin-types";
import { mockAdminOverview } from "@/lib/mock-admin-data";
import {
  signedOutAdminSession,
  type AdminSession,
} from "@/lib/admin-auth";
import { Footer } from "@/components/shared/footer";
import { PageRenderBoundary } from "@/components/shared/page-render-boundary";
import { DesktopSidebar } from "@/components/shell/desktop-sidebar";
import { useApiHealth } from "@/components/shared/api-health-provider";
import { MobileAppBar, MobileBottomNav } from "@/components/shell/mobile-nav";
import { PageHeader } from "@/components/shell/page-header";
import { AccessSettingsPage } from "@/components/settings/access-settings-page";
import { UserSettingsPage } from "@/components/settings/user-settings-page";
import { ChannelsSyncPage } from "@/components/settings/channels-sync-page";
import { MissionStudiosPage } from "@/components/modules/mission-studios-page";
import { PlanningModulePage } from "@/components/modules/planning-module-page";
import { StudioPage } from "@/components/studio/studio-page";
import { GuidePage } from "@/components/console/guide-page";
import { OverviewPage } from "@/components/console/overview-page";
import { PublishingPage } from "@/components/console/publishing-page";
import { LogsPage } from "@/components/console/logs-page";
import { AnalyticsPage } from "@/components/console/analytics-page";
import styles from "@/components/control-map-shell.module.css";

import type { ModuleItem } from "@/components/data/modules-data";

import {
  findModule,
  findStudioForRoute,
  isStudioWorkspaceRoute,
  normalizeRoute,
  pageDescriptionFor,
  pageTitleFor,
  routeFromPath,
} from "@/components/data/route-helpers";

export function ControlMapShell({
  route,
  initialSession = signedOutAdminSession,
}: {
  route?: string;
  initialSession?: AdminSession;
}) {
  const pathname = usePathname();
  const returnTo = pathname && pathname.startsWith("/admin") ? pathname : "/admin";
  const routeKey = normalizeRoute(route ?? routeFromPath(pathname));
  const {
    data,
    isFetching,
    isLoading,
    isError,
    error,
    refetch,
  } = useQuery({
    queryKey: ["admin-overview", mockAdminOverview.guildId],
    queryFn: () => getAdminOverview(mockAdminOverview.guildId),
  });
  const health = useApiHealth();

  const { data: adminSession = signedOutAdminSession, isFetching: sessionFetching } = useQuery({
    queryKey: ["admin-session"],
    queryFn: getAdminSession,
    initialData: initialSession,
    staleTime: 30_000,
    retry: false,
  });

  if (isLoading && !data) {
    return (
      <div className="min-h-dvh flex items-center justify-center bg-background text-foreground">
        <div className="flex flex-col items-center gap-4 text-muted-foreground">
          <div className="h-8 w-8 animate-spin rounded-full border-4 border-current border-t-transparent" />
          <p>Connecting to Rust Backend...</p>
        </div>
      </div>
    );
  }

  if (!data && isError) {
    return (
      <div className="min-h-dvh flex items-center justify-center bg-background text-foreground px-4">
        <div className="max-w-lg space-y-4 rounded-lg border border-border bg-card p-6 text-card-foreground shadow">
          <p className="text-lg font-semibold">Rust backend unavailable.</p>
          <p className="text-sm text-muted-foreground">
            {error instanceof Error ? error.message : "Unable to reach /api/tjarvis/admin/overview from the Next server."}
          </p>
          <div className="flex gap-3">
            <button
              type="button"
              onClick={() => {
                void refetch();
              }}
              className="rounded-md bg-primary px-3 py-2 text-sm font-semibold text-primary-foreground hover:bg-primary/90"
            >
              Retry
            </button>
            <a
              href="/admin"
              className="inline-flex items-center rounded-md border border-border px-3 py-2 text-sm font-semibold hover:bg-muted"
            >
              Refresh page
            </a>
          </div>
        </div>
      </div>
    );
  }

  if (!data) {
    return (
      <div className="min-h-dvh flex items-center justify-center bg-background text-foreground px-4">
        <div className="max-w-lg space-y-3 rounded-lg border border-border bg-card p-6 text-card-foreground shadow">
          <p className="text-lg font-semibold">Rust backend not ready yet.</p>
          <p className="text-sm text-muted-foreground">Waiting for API data before rendering admin shell.</p>
        </div>
      </div>
    );
  }

  const activeModule = findModule(routeKey);
  const pageTitle = pageTitleFor(routeKey, activeModule);
  const pageDescription = pageDescriptionFor(routeKey, activeModule);

  return (
    <div className="min-h-dvh bg-background text-foreground">
      <MobileAppBar overview={data} session={adminSession} returnTo={returnTo} isSessionFetching={sessionFetching} />
      <div className={styles.shell}>
        <DesktopSidebar
          overview={data}
          activeRoute={routeKey}
          session={adminSession}
          returnTo={returnTo}
          isSessionFetching={sessionFetching}
        />
        <main className={styles.main}>
          <PageHeader
            overview={data}
            title={pageTitle}
            description={pageDescription}
            isFetching={isFetching || health.status === "unknown"}
          />
          <motion.div
            className={styles.content}
            initial={{ opacity: 0, y: 10 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.2, ease: "easeOut" }}
          >
            <PageRenderBoundary fallbackRoute="/admin" currentRoute={routeKey === "overview" ? "/admin" : `/admin/${routeKey}`}>
              {renderPage(routeKey, data, adminSession, activeModule)}
            </PageRenderBoundary>
          </motion.div>
          <Footer />
        </main>
      </div>
      <MobileBottomNav activeRoute={routeKey} />
    </div>
  );
}

function renderPage(
  routeKey: string,
  overview: AdminOverview,
  adminSession: AdminSession,
  activeModule?: ModuleItem
) {
  const studio = findStudioForRoute(routeKey);
  if (routeKey === "overview") {
    return <OverviewPage overview={overview} />;
  }
  if (routeKey === "guide") {
    return <GuidePage overview={overview} />;
  }
  if (routeKey === "publishing") {
    return <PublishingPage overview={overview} />;
  }
  if (routeKey === "logs") {
    return <LogsPage overview={overview} />;
  }
  if (routeKey === "analytics") {
    return <AnalyticsPage overview={overview} />;
  }
  if (routeKey === "modules") {
    return <MissionStudiosPage overview={overview} />;
  }
  if (routeKey === "user-settings") {
    return <UserSettingsPage overview={overview} session={adminSession} />;
  }
  if (routeKey === "channels") {
    return <ChannelsSyncPage overview={overview} session={adminSession} />;
  }
  if (routeKey === "settings") {
    return <AccessSettingsPage overview={overview} session={adminSession} />;
  }
  if (studio) {
    return (
      <StudioPage
        studio={studio}
        overview={overview}
        session={adminSession}
        mode={isStudioWorkspaceRoute(routeKey) ? "workspace" : "overview"}
      />
    );
  }
  if (activeModule) {
    return <PlanningModulePage moduleItem={activeModule} />;
  }
  return <MissionStudiosPage overview={overview} />;
}
