"use client";

import { usePathname } from "next/navigation";
import { motion } from "framer-motion";
import { useQuery } from "@tanstack/react-query";

import { getAdminOverview } from "@/lib/admin-api";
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

async function getAdminSession() {
  try {
    const response = await fetch("/api/tjarvis/admin/session", {
      cache: "no-store",
    });

    if (!response.ok) {
      return signedOutAdminSession;
    }

    return (await response.json()) as AdminSession;
  } catch {
    return signedOutAdminSession;
  }
}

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
  const { data, isFetching } = useQuery({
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

  if (!data) {
    return (
      <div className="min-h-dvh flex items-center justify-center bg-background text-foreground">
        <div className="flex flex-col items-center gap-4 text-muted-foreground">
          <div className="h-8 w-8 animate-spin rounded-full border-4 border-current border-t-transparent" />
          <p>Connecting to Rust Backend...</p>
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
    return <UserSettingsPage overview={overview} />;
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
