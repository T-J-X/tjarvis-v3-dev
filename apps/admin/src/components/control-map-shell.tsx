"use client";

import { usePathname } from "next/navigation";
import { motion, MotionConfig } from "framer-motion";
import { useIsMutating, useQuery } from "@tanstack/react-query";

import { adminWriteModeQuery, getAdminOverview, getAdminSession } from "@/lib/admin-api";
import type { AdminOverview } from "@/lib/admin-types";
import {
  signedOutAdminSession,
  type AdminSession,
} from "@/lib/admin-auth";
import { Footer } from "@/components/shared/footer";
import { PageRenderBoundary } from "@/components/shared/page-render-boundary";
import { DesktopSidebar } from "@/components/shell/desktop-sidebar";
import { ApiHealthProvider } from "@/components/shared/api-health-provider";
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
import mesh from "@/components/studio/translation-studio.module.css";
import { cn } from "@/lib/utils";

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
  const { data: adminSession, isFetching: sessionFetching } = useQuery({
    queryKey: ["admin-session", initialSession.guild_id, initialSession.user_id],
    queryFn: getAdminSession,
    initialData: initialSession,
    staleTime: 30_000,
    retry: false,
  });
  const guildId = adminSession.authenticated ? adminSession.guild_id?.trim() ?? "" : "";
  const {
    data: overview,
    isFetching,
    isLoading,
    isError,
    error,
    refetch,
  } = useQuery({
    queryKey: ["admin-overview", guildId],
    queryFn: () => getAdminOverview(guildId),
    enabled: Boolean(guildId),
    refetchInterval: 30_000,
    networkMode: "always",
  });
  const modeOptions = adminWriteModeQuery(guildId);
  const modeQuery = useQuery({
    ...modeOptions,
    enabled: Boolean(guildId && overview),
    networkMode: "always",
  });
  const updatingMode = useIsMutating({ mutationKey: modeOptions.queryKey }) > 0;
  const mode = modeQuery.data?.ok ? modeQuery.data.payload : null;
  const data = overview && mode ? { ...overview, writeMode: mode.writeMode } : overview;

  if (!guildId) {
    return (
      <div role="alert" className="min-h-dvh flex flex-col items-center justify-center gap-4 px-4">
        <h1 className="text-lg font-semibold">A signed-in Discord server is required.</h1>
        <a href={`/admin/login?return_to=${encodeURIComponent(returnTo)}`} className="underline">Sign in again</a>
      </div>
    );
  }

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
            <button
              type="button"
              onClick={() => window.location.reload()}
              className="inline-flex items-center rounded-md border border-border px-3 py-2 text-sm font-semibold hover:bg-muted"
            >
              Refresh page
            </button>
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
  const requiresMode = isStudioWorkspaceRoute(routeKey) || routeKey === "publishing";
  const actionsBlocked = isError || updatingMode || (requiresMode && !mode);
  const pageTitle = pageTitleFor(routeKey, activeModule);
  const pageDescription = pageDescriptionFor(routeKey, activeModule);

  return (
    <ApiHealthProvider key={guildId} value={{
      status: isError ? "degraded" : "healthy",
      mode,
      updatingMode,
    }}>
      <MotionConfig reducedMotion="user">
        <div className={styles.console}>
          <a className={styles.skip} href="#console-main">Skip to main content</a>
          <MobileAppBar overview={data} session={adminSession} returnTo={returnTo} isSessionFetching={sessionFetching} />
          <div className={styles.shell}>
            <DesktopSidebar
              overview={data}
              activeRoute={routeKey}
              session={adminSession}
              returnTo={returnTo}
              isSessionFetching={sessionFetching}
            />
            <main
              id="console-main"
              tabIndex={-1}
              className={cn(styles.main, routeKey === "translation/studio" && mesh.studio)}
            >
              <PageHeader
                session={adminSession}
                title={pageTitle}
                description={pageDescription}
                isFetching={isFetching || modeQuery.isFetching}
              />
              {isError || (requiresMode && !mode) ? (
                <div className="mb-4 flex flex-wrap items-center gap-2 rounded-md border p-3 text-sm" role="alert">
                  <p>{isError
                    ? "The server overview could not be refreshed. Cached data is read-only."
                    : modeQuery.isFetching
                      ? "Checking publishing mode…"
                      : modeQuery.data?.error ?? "Publishing mode is unavailable. Changes are disabled."}</p>
                  <button type="button" className="underline" disabled={isFetching || modeQuery.isFetching}
                    onClick={() => void Promise.all([refetch(), modeQuery.refetch()])}>
                    Retry
                  </button>
                </div>
              ) : null}
              <motion.div
                className={styles.content}
                inert={actionsBlocked}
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
      </MotionConfig>
    </ApiHealthProvider>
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
    return <PublishingPage overview={overview} session={adminSession} />;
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
