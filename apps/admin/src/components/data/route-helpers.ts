import {
  missionStudios,
  modules,
  studioIcons,
  taskFlows,
  type ModuleItem,
  type OwnerTask,
  type TaskFlow,
} from "@/components/data/modules-data";

export function routeFromPath(pathname: string | null) {
  if (!pathname || pathname === "/admin") {
    return "overview";
  }
  return pathname.replace(/^\/admin\/?/, "");
}

export function normalizeRoute(route: string) {
  const clean = route.replace(/^\/+|\/+$/g, "");
  if (!clean || clean === "home") {
    return "overview";
  }
  const parts = clean.split("/").filter(Boolean);
  const normalized = parts.map((part, index) => {
    if (index === 0 && (part === "setup" || part === "access")) {
      return "settings";
    }
    if (index === 0 && part === "role-panels") {
      return "roles";
    }
    return part;
  });
  return normalized.join("/");
}

export function baseRouteForStudio(routeKey: string) {
  const clean = normalizeRoute(routeKey);
  return clean.endsWith("/studio") ? clean.slice(0, -"/studio".length) : clean;
}

export function isStudioWorkspaceRoute(routeKey: string) {
  return normalizeRoute(routeKey).endsWith("/studio");
}

export function studioWorkspaceHref(studio: { href: string }) {
  const href = studio.href.replace(/\/+$/g, "");
  return href.endsWith("/studio") ? href : `${href}/studio`;
}

export function studioWorkspaceTitle(studio: { title: string }) {
  return studio.title.endsWith(" Studio") ? studio.title : `${studio.title} Studio`;
}

function routeMatchesTask(routeKey: string, taskRoute: string) {
  return routeKey === taskRoute || routeKey.startsWith(`${taskRoute}/`);
}

export function findModule(routeKey: string) {
  const baseRoute = baseRouteForStudio(routeKey);
  return modules.find((item) => item.id === baseRoute || normalizeRoute(item.href.replace(/^\/admin\/?/, "")) === baseRoute);
}

export function findStudioById(id: string) {
  return missionStudios.find((studio) => studio.id === id);
}

export function ownerTaskForStudio(id: string): OwnerTask | undefined {
  const studio = findStudioById(id);
  if (!studio) {
    return undefined;
  }
  return {
    id: `studio-${studio.id}`,
    title: studio.title,
    href: studioWorkspaceHref(studio),
    description: studio.primaryFact,
    status: studio.status,
    icon: studioIcons[studio.theme],
    source: "studio",
  };
}

export function ownerTaskForModule(id: string): OwnerTask | undefined {
  const moduleItem = findModule(id);
  if (!moduleItem || moduleItem.status === "planning" || moduleItem.id === "modules") {
    return undefined;
  }
  return {
    id: `module-${moduleItem.id}`,
    title: moduleItem.title,
    href: moduleItem.href,
    description: moduleItem.benefit,
    status: moduleItem.status,
    icon: moduleItem.icon,
    source: "module",
  };
}

export function ownerTasksForFlow(flow: TaskFlow) {
  return [
    ...flow.studioIds.map(ownerTaskForStudio),
    ...flow.moduleIds.map(ownerTaskForModule),
  ].filter(Boolean) as OwnerTask[];
}

export function pageTitleFor(routeKey: string, activeModule?: ModuleItem) {
  const studio = findStudioForRoute(routeKey);
  if (studio && isStudioWorkspaceRoute(routeKey)) {
    return studioWorkspaceTitle(studio);
  }
  if (routeKey === "overview") return "Server Overview";
  if (routeKey === "settings") return "Server Settings";
  if (routeKey === "logs") return "Activity Logs";
  if (routeKey === "guide") {
    return "Launch Guide";
  }
  if (routeKey === "publishing") {
    return "Publishing Bank";
  }
  if (routeKey === "channels") {
    return "Discord Sync";
  }
  if (routeKey === "modules") {
    return "Modules";
  }
  if (routeKey === "user-settings") {
    return "User Settings";
  }
  if (studio) {
    return studio.title;
  }
  return activeModule?.title ?? "Modules";
}

export function pageDescriptionFor(routeKey: string, activeModule?: ModuleItem) {
  const studio = findStudioForRoute(routeKey);
  if (studio && isStudioWorkspaceRoute(routeKey)) {
    return "";
  }
  if (routeKey === "overview") return "";
  if (routeKey === "settings") return "Review who can manage this server and which Discord roles grant access.";
  if (routeKey === "logs") return "Search recent changes to this server and review recorded actions.";
  if (routeKey === "guide") {
    return "Check permissions, sync Discord and prepare this server for publishing.";
  }
  if (routeKey === "publishing") {
    return "Review and change the publishing mode shared by every studio in this server.";
  }
  if (routeKey === "modules") {
    return "Choose a task to configure your server, manage members or review activity.";
  }
  if (routeKey === "user-settings") {
    return "Manage your session and local console preferences.";
  }
  if (routeKey === "channels") {
    return "Refresh cached channels and roles from Discord so studio selectors stay current.";
  }
  if (studio) {
    return studio.summary;
  }
  return activeModule?.benefit ?? "Review the workflow, status, and next safe action.";
}

export function primaryActive(id: string, routeKey: string) {
  const baseRoute = baseRouteForStudio(routeKey);
  if (id === "overview") {
    return baseRoute === "overview";
  }
  if (baseRoute === "modules") {
    return id === "member-setup";
  }
  if (baseRoute === "user-settings") {
    return id === "review-settings";
  }
  if (baseRoute === "moderation") return id === "community-tools";
  if (["publishing", "proof-queue", "analytics", "logs"].includes(baseRoute)) {
    return id === "review-settings";
  }
  const activeModule = findModule(baseRoute);
  if (activeModule?.status === "planning") {
    if (id === "member-setup" && activeModule.category === "Members") {
      return true;
    }
    if (id === "review-settings" && activeModule.category === "System") {
      return true;
    }
  }
  const flow = taskFlows.find((item) => item.id === id);
  if (!flow) {
    return false;
  }
  return ownerTasksForFlow(flow).some((task) => {
    const taskRoute = baseRouteForStudio(routeFromPath(task.href));
    return routeMatchesTask(baseRoute, taskRoute);
  });
}

export function findStudioForRoute(routeKey: string) {
  const baseRoute = baseRouteForStudio(routeKey);
  const exactStudio = missionStudios.find((studio) => studio.id === baseRoute);
  if (exactStudio) {
    return exactStudio;
  }

  const activeModule = findModule(baseRoute);
  if (activeModule?.status === "planning") {
    return undefined;
  }

  return missionStudios.find((studio) => studio.moduleIds.includes(baseRoute));
}
