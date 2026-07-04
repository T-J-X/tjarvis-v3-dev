import { statusScore } from "@/components/shared/status";
import {
  launchSteps,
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

export function readinessPercent(tasks: OwnerTask[]) {
  if (tasks.length === 0) {
    return 0;
  }
  const score = tasks.reduce((total, task) => total + statusScore(task.status), 0);
  return Math.round(score / tasks.length);
}

export function launchProgress() {
  const score = launchSteps.reduce((total, step) => total + statusScore(step.state), 0);
  return Math.round(score / launchSteps.length);
}

export function pageTitleFor(routeKey: string, activeModule?: ModuleItem) {
  const studio = findStudioForRoute(routeKey);
  if (studio && isStudioWorkspaceRoute(routeKey)) {
    return `${studio.title} Studio`;
  }
  if (routeKey === "overview") {
    return "Server Console";
  }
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
    return "Task Flows";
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
    return `Dedicated builder for ${studio.title}, with Rust-backed configurations and proof visible on one page.`;
  }
  if (routeKey === "overview") {
    return "What needs attention, what is safe to preview, and where the next owner action lives.";
  }
  if (routeKey === "guide") {
    return "A guided launch desk for setup, Doctor checks, module choices, previews, and safe publish proof.";
  }
  if (routeKey === "publishing") {
    return "Banked studio mode snapshots for quick live/test switching and proof review.";
  }
  if (routeKey === "modules") {
    return "Four owner-led paths for setup, member experience, community tools, and review.";
  }
  if (routeKey === "user-settings") {
    return "Owner preferences, console feel, and session posture.";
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
    const taskRoute = normalizeRoute(task.href.replace(/^\/admin\/?/, ""));
    return routeMatchesTask(routeKey, taskRoute) || routeMatchesTask(baseRoute, taskRoute);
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
