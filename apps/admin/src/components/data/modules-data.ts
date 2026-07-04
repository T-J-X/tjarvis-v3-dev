import {
  ActivityIcon,
  BellIcon,
  BotIcon,
  CalendarDaysIcon,
  CommandIcon,
  DatabaseIcon,
  GaugeIcon,
  GiftIcon,
  HeartHandshakeIcon,
  LanguagesIcon,
  LayoutDashboardIcon,
  ListChecksIcon,
  LockKeyholeIcon,
  MessageSquareIcon,
  MusicIcon,
  RadioTowerIcon,
  SettingsIcon,
  ShieldCheckIcon,
  SparklesIcon,
  TicketIcon,
  UserRoundCogIcon,
  UsersRoundIcon,
  WrenchIcon,
  type LucideIcon,
} from "lucide-react";

import type { ReadinessState } from "@/components/shared/status";

export type PrimaryArea = {
  id: string;
  label: string;
  hint: string;
  href: string;
  icon: LucideIcon;
};

export type ModuleItem = {
  id: string;
  title: string;
  shortTitle: string;
  category: "Set Up" | "Automate" | "Members" | "Staff" | "System";
  href: string;
  icon: LucideIcon;
  status: ReadinessState;
  benefit: string;
  next: string;
};

export type StudioTheme =
  | "translation"
  | "calendar"
  | "identity"
  | "lifecycle"
  | "intake"
  | "roles"
  | "safety"
  | "commands"
  | "readiness"
  | "ops";

export type StudioMetric = {
  label: string;
  value: string;
};

export type MissionStudio = {
  id: string;
  title: string;
  href: string;
  moduleIds: string[];
  theme: StudioTheme;
  status: ReadinessState;
  summary: string;
  primaryFact: string;
  actionLabel: string;
  proof: string;
  metrics: StudioMetric[];
  stages: string[];
  tools: string[];
};

export type TaskFlowId = "get-ready" | "member-setup" | "community-tools" | "review-settings";

export type TaskFlow = {
  id: TaskFlowId;
  label: string;
  title: string;
  description: string;
  href: string;
  studioIds: string[];
  moduleIds: string[];
};

export type OwnerTask = {
  id: string;
  title: string;
  href: string;
  description: string;
  status: ReadinessState;
  icon: LucideIcon;
  source: "studio" | "module";
};

export type ProofItem = {
  id: string;
  label: string;
  detail: string;
  href: string;
  state: ReadinessState;
};

export type StudioEndpoint = {
  label: string;
  description: string;
  path: string;
  countKey?: string;
};

export type StudioEndpointResult = {
  ok: boolean;
  status: number;
  payload: unknown;
  error?: string;
};

export const proofQueue: ProofItem[] = [
  {
    id: "translation-smoke",
    label: "Translation smoke",
    detail: "Post once in a test channel and confirm FR and DE webhook output.",
    href: "/admin/translation",
    state: "needs-proof",
  },
  {
    id: "reaction-mirror",
    label: "Reaction mirror split",
    detail: "Confirm a reaction from one language lane appears across its paired lane.",
    href: "/admin/translation",
    state: "needs-proof",
  },
  {
    id: "doctor-preflight",
    label: "Doctor preflight",
    detail: "Run permission checks before any broader publish path is opened.",
    href: "/admin/doctor",
    state: "watch",
  },
  {
    id: "log-receipt",
    label: "Receipt review",
    detail: "Check activity logs after the proof so the owner can trust the result.",
    href: "/admin/logs",
    state: "ready",
  },
];

export const moduleHubIds = [
  "translation",
  "events",
  "onboarding",
  "roles",
  "tickets",
  "polls",
  "automod",
  "commands",
] as const;

export const studioHubIds = ["translation", "events", "webhooks", "welcome", "roles", "tickets", "commands", "safety"] as const;

export const primaryAreas: PrimaryArea[] = [
  { id: "overview", label: "Console", hint: "Today", href: "/admin", icon: LayoutDashboardIcon },
  { id: "get-ready", label: "Launch", hint: "Setup", href: "/admin/guide", icon: ShieldCheckIcon },
  { id: "member-setup", label: "Modules", hint: "Add + edit", href: "/admin/modules", icon: UsersRoundIcon },
  { id: "community-tools", label: "Operate", hint: "Daily tools", href: "/admin/tickets", icon: TicketIcon },
  { id: "review-settings", label: "Settings", hint: "Owner", href: "/admin/settings", icon: SettingsIcon },
];

export const modules: ModuleItem[] = [
  {
    id: "guide",
    title: "Launch Guide",
    shortTitle: "Guide",
    category: "Set Up",
    href: "/admin/guide",
    icon: ListChecksIcon,
    status: "watch",
    benefit: "Step through setup without digging through every module.",
    next: "Run Doctor and clear the remaining publish gates.",
  },
  {
    id: "guilds",
    title: "Server Switcher",
    shortTitle: "Guilds",
    category: "Set Up",
    href: "/admin/guilds",
    icon: UsersRoundIcon,
    status: "ready",
    benefit: "See the Discord servers TJARVIS can manage.",
    next: "Keep the test guild selected for live proof.",
  },
  {
    id: "channels",
    title: "Discord Sync",
    shortTitle: "Sync",
    category: "Set Up",
    href: "/admin/channels",
    icon: DatabaseIcon,
    status: "ready",
    benefit: "Keep channels, roles, and permissions fresh.",
    next: "Sync after Discord role or channel changes.",
  },
  {
    id: "doctor",
    title: "Permissions Doctor",
    shortTitle: "Doctor",
    category: "Set Up",
    href: "/admin/doctor",
    icon: ShieldCheckIcon,
    status: "watch",
    benefit: "Find blockers before a module posts to Discord.",
    next: "Use this before switching any route to live.",
  },
  {
    id: "translation",
    title: "Translation Mesh",
    shortTitle: "Translate",
    category: "Automate",
    href: "/admin/translation",
    icon: LanguagesIcon,
    status: "needs-proof",
    benefit: "Mirror multilingual channel conversations through webhooks.",
    next: "Prove one controlled live message in the test guild.",
  },
  {
    id: "events",
    title: "Events",
    shortTitle: "Events",
    category: "Automate",
    href: "/admin/events",
    icon: CalendarDaysIcon,
    status: "test-mode",
    benefit: "Import calendars, preview posts, and schedule reminders.",
    next: "Wire RSVP and scheduled-event sync before claiming parity.",
  },
  {
    id: "onboarding",
    title: "Welcome Messages",
    shortTitle: "Welcome",
    category: "Automate",
    href: "/admin/onboarding",
    icon: BellIcon,
    status: "test-mode",
    benefit: "Preview join, leave, and autorole flows.",
    next: "Prove live join/leave delivery from the gateway.",
  },
  {
    id: "roles",
    title: "Role Menus",
    shortTitle: "Roles",
    category: "Members",
    href: "/admin/role-panels",
    icon: UserRoundCogIcon,
    status: "needs-proof",
    benefit: "Publish button/select-menu role panels.",
    next: "Prove publish and role mutation with hierarchy checks.",
  },
  {
    id: "reaction-roles",
    title: "Reaction Roles",
    shortTitle: "Reactions",
    category: "Members",
    href: "/admin/reaction-roles",
    icon: SparklesIcon,
    status: "test-mode",
    benefit: "Bind reactions to role grants and removals.",
    next: "Repair deleted messages and prove live role mutations.",
  },
  {
    id: "levels",
    title: "Levels + XP",
    shortTitle: "Levels",
    category: "Members",
    href: "/admin/levels",
    icon: GaugeIcon,
    status: "planning",
    benefit: "Track XP, leaderboards, and reward roles.",
    next: "Add anti-farm controls and rank-card output.",
  },
  {
    id: "birthdays",
    title: "Birthdays",
    shortTitle: "Birthdays",
    category: "Members",
    href: "/admin/birthdays",
    icon: HeartHandshakeIcon,
    status: "planning",
    benefit: "Schedule timezone-aware member celebrations.",
    next: "Prove scheduled announcement delivery.",
  },
  {
    id: "reputation",
    title: "Reputation + Economy",
    shortTitle: "Reputation",
    category: "Members",
    href: "/admin/reputation",
    icon: GiftIcon,
    status: "planning",
    benefit: "Manage reputation, balances, and shop rewards.",
    next: "Add owner-safe adjustments and anti-abuse limits.",
  },
  {
    id: "tickets",
    title: "Tickets + Forms",
    shortTitle: "Tickets",
    category: "Staff",
    href: "/admin/tickets",
    icon: TicketIcon,
    status: "test-mode",
    benefit: "Open support intake and staff routing workflows.",
    next: "Create private channels/threads, transcripts, and reopen flow.",
  },
  {
    id: "polls",
    title: "Polls + Giveaways",
    shortTitle: "Polls",
    category: "Staff",
    href: "/admin/polls",
    icon: MessageSquareIcon,
    status: "blocked",
    benefit: "Run polls, giveaways, winners, and rerolls.",
    next: "Finish close, draw, reroll, and Discord update lifecycle.",
  },
  {
    id: "commands",
    title: "Commands",
    shortTitle: "Commands",
    category: "Staff",
    href: "/admin/commands",
    icon: CommandIcon,
    status: "test-mode",
    benefit: "Render custom responses and aliases.",
    next: "Prove live channel responses with cooldowns.",
  },
  {
    id: "moderation",
    title: "Moderation",
    shortTitle: "Moderation",
    category: "Staff",
    href: "/admin/moderation",
    icon: WrenchIcon,
    status: "needs-proof",
    benefit: "Plan warn, timeout, kick, ban, purge, and lock actions.",
    next: "Add live executor proof and rate-limit handling.",
  },
  {
    id: "automod",
    title: "AutoMod",
    shortTitle: "AutoMod",
    category: "Staff",
    href: "/admin/automod",
    icon: BotIcon,
    status: "needs-proof",
    benefit: "Detect invites, spam, caps, mentions, and regex matches.",
    next: "Prove delete, warn, timeout, escalation, and case log.",
  },
  {
    id: "modules",
    title: "Module Directory",
    shortTitle: "Modules",
    category: "System",
    href: "/admin/modules",
    icon: ListChecksIcon,
    status: "watch",
    benefit: "See what is active, in test mode, planned, or blocked.",
    next: "Use statuses to pick the next completion slice.",
  },
  {
    id: "webhooks",
    title: "Posting Identities",
    shortTitle: "Webhooks",
    category: "System",
    href: "/admin/webhooks",
    icon: RadioTowerIcon,
    status: "watch",
    benefit: "Manage safe module posting identities.",
    next: "Keep target webhooks healthy before live output.",
  },
  {
    id: "logs",
    title: "Activity Logs",
    shortTitle: "Activity",
    category: "System",
    href: "/admin/logs",
    icon: ActivityIcon,
    status: "ready",
    benefit: "Review admin and worker activity.",
    next: "Use logs during every test-guild smoke.",
  },
  {
    id: "proof-queue",
    title: "Proof Queue",
    shortTitle: "Proof Queue",
    category: "System",
    href: "/admin/proof-queue",
    icon: ListChecksIcon,
    status: "planning",
    benefit: "Verify and approve dry-run tests before live deployment.",
    next: "Split queue from general logs.",
  },
  {
    id: "analytics",
    title: "Analytics",
    shortTitle: "Analytics",
    category: "System",
    href: "/admin/analytics",
    icon: ActivityIcon,
    status: "planning",
    benefit: "View detailed statistics and usage metrics.",
    next: "Implement telemetry dashboards.",
  },
  {
    id: "backups",
    title: "Backups",
    shortTitle: "Backups",
    category: "System",
    href: "/admin/backups",
    icon: DatabaseIcon,
    status: "ready",
    benefit: "Verify the PostgreSQL safety net.",
    next: "Keep restore checks visible before live expansion.",
  },
  {
    id: "settings",
    title: "Settings + Access",
    shortTitle: "Settings",
    category: "System",
    href: "/admin/settings",
    icon: LockKeyholeIcon,
    status: "watch",
    benefit: "Review RBAC, mode, privacy, and account controls.",
    next: "Keep live-mode confirmation explicit.",
  },
  {
    id: "music",
    title: "Music",
    shortTitle: "Music",
    category: "System",
    href: "/admin/music",
    icon: MusicIcon,
    status: "planning",
    benefit: "Track queue concepts without claiming live playback.",
    next: "Scope live playback or remove it from parity claims.",
  },
];

export const launchSteps = [
  { label: "Connect Discord", detail: "OAuth and owner access", state: "ready" as const },
  { label: "Sync Server", detail: "Channels and roles", state: "ready" as const },
  { label: "Run Doctor", detail: "Permission preflight", state: "watch" as const },
  { label: "Choose Modules", detail: "Enable real workflows", state: "watch" as const },
  { label: "Preview Output", detail: "Test mode receipts", state: "test-mode" as const },
  { label: "Publish Safely", detail: "One controlled proof", state: "needs-proof" as const },
];

export const missionStudios: MissionStudio[] = [
  {
    id: "translation",
    title: "Translation Mesh",
    href: "/admin/translation",
    moduleIds: ["translation"],
    theme: "translation",
    status: "needs-proof",
    summary: "Map language channels, preserve speaker identity, mirror reactions, and inspect delivery receipts before live rollout.",
    primaryFact: "EN, FR, and DE routes need one controlled live proof.",
    actionLabel: "Open mesh controls",
    proof: "Reaction mirrors are test mode proven; live translated webhook output still needs a narrow test-guild smoke.",
    metrics: [
      { label: "Mesh channels", value: "2" },
      { label: "Provider catalog", value: "50 languages" },
      { label: "Live proof", value: "Needed" },
    ],
    stages: ["Map channels", "Preview text", "Queue delivery", "Prove output"],
    tools: ["Route map", "Delivery timeline", "Reaction mirror receipts"],
  },
  {
    id: "events",
    title: "Events Calendar",
    href: "/admin/events",
    moduleIds: ["events"],
    theme: "calendar",
    status: "test-mode",
    summary: "Schedule recurring events, reminders, role mentions, and Discord-style previews from one calendar workspace.",
    primaryFact: "Recurring posts and reminders exist; RSVP and scheduled-event sync remain unfinished.",
    actionLabel: "Open calendar studio",
    proof: "Test mode reminders are safe to inspect while Discord scheduled-event sync is still a future executor slice.",
    metrics: [
      { label: "Cadence", value: "Daily + weekly" },
      { label: "Reminders", value: "Queued" },
      { label: "RSVP", value: "Planned" },
    ],
    stages: ["Import feed", "Compose preview", "Schedule reminder", "Sync Discord"],
    tools: ["Week planner", "Reminder queue", "Template preview"],
  },
  {
    id: "webhooks",
    title: "Posting Identities",
    href: "/admin/webhooks",
    moduleIds: ["webhooks"],
    theme: "identity",
    status: "watch",
    summary: "Create Discord posting aliases, attach avatar URLs, test sends, and keep delivery receipts tied to Rust.",
    primaryFact: "Alias posting is Rust-backed; live output remains gated by webhook health and write mode.",
    actionLabel: "Open identity builder",
    proof: "Each alias should be checked and test-sent before Event Studio or Translation Studio relies on it.",
    metrics: [
      { label: "Aliases", value: "Create + test" },
      { label: "Avatars", value: "Stored" },
      { label: "Receipts", value: "Rust logged" },
    ],
    stages: ["Pick channel", "Name alias", "Set avatar", "Generate webhook", "Send test"],
    tools: ["Alias table", "Webhook generator", "Discord preview", "Delivery receipts"],
  },
  {
    id: "welcome",
    title: "Welcome Studio",
    href: "/admin/onboarding",
    moduleIds: ["onboarding"],
    theme: "intake",
    status: "test-mode",
    summary: "Shape first-touch messages, role checks, departure notes, and safe test output without hiding executor limits.",
    primaryFact: "Welcome previews are inspectable; live arrival and departure executor proof is still required.",
    actionLabel: "Open welcome studio",
    proof: "Owner-facing copy should be tested against a real member join path before parity is claimed.",
    metrics: [
      { label: "Arrival copy", value: "Ready" },
      { label: "Role check", value: "Guarded" },
      { label: "Live join", value: "Needs proof" },
    ],
    stages: ["Pick channel", "Compose arrival", "Check roles", "Test mode", "Prove join"],
    tools: ["Message preview", "Role guard", "Departure receipt"],
  },
  {
    id: "polls",
    title: "Polls + Giveaways",
    href: "/admin/polls",
    moduleIds: ["polls"],
    theme: "lifecycle",
    status: "blocked",
    summary: "Create, publish, close, draw, reroll, and audit community decisions without hiding the remaining Discord proof gap.",
    primaryFact: "Lifecycle jobs exist, but live Discord publish/update proof is still blocked.",
    actionLabel: "Open lifecycle studio",
    proof: "Keep this route visibly blocked until a test-guild publish/update smoke proves real Discord output.",
    metrics: [
      { label: "Lifecycle", value: "Test mode proven" },
      { label: "Live publish", value: "Blocked" },
      { label: "Audit trail", value: "Ready" },
    ],
    stages: ["Draft", "Publish", "Vote or enter", "Close", "Draw or reroll"],
    tools: ["Results board", "Winner audit", "Delivery receipts"],
  },
  {
    id: "commands",
    title: "Commands",
    href: "/admin/commands",
    moduleIds: ["commands"],
    theme: "commands",
    status: "test-mode",
    summary: "Build custom responses, aliases, cooldown proof, and controlled test sends from one command builder.",
    primaryFact: "Custom command records and alias endpoints are live; Discord response proof stays gated by test sends.",
    actionLabel: "Open command builder",
    proof: "A command should only be armed after the Rust renderer test returns clean output and delivery receipts are visible.",
    metrics: [
      { label: "Custom commands", value: "Rust-backed" },
      { label: "Aliases", value: "Editable" },
      { label: "Live response", value: "Test first" },
    ],
    stages: ["Draft response", "Map alias", "Render test", "Set cooldown", "Prove output"],
    tools: ["Response builder", "Alias table", "Render tester"],
  },
  {
    id: "tickets",
    title: "Tickets",
    href: "/admin/tickets",
    moduleIds: ["tickets"],
    theme: "intake",
    status: "test-mode",
    summary: "Design intake forms, staff routing, private handoff, close state, and transcript proof from a support queue.",
    primaryFact: "Forms and test mode opens exist; Discord channel/thread lifecycle still needs executor proof.",
    actionLabel: "Open intake studio",
    proof: "No private ticket channel should be claimed until open, claim, close, archive, and transcript are proven.",
    metrics: [
      { label: "Forms", value: "Ready" },
      { label: "Open flow", value: "Test mode" },
      { label: "Transcript", value: "Needed" },
    ],
    stages: ["Panel", "Form", "Queue", "Staff claim", "Transcript"],
    tools: ["Form builder", "Routing queue", "Close checklist"],
  },
  {
    id: "roles",
    title: "Role Self-Serve",
    href: "/admin/role-panels",
    moduleIds: ["roles", "reaction-roles", "levels", "reputation"],
    theme: "roles",
    status: "needs-proof",
    summary: "Publish role menus, reaction bindings, hierarchy checks, repair flows, and reward routes from one role workbench.",
    primaryFact: "Test mode publish and reaction receipts exist; live mutation proof remains required.",
    actionLabel: "Open role studio",
    proof: "Role hierarchy and Manage Roles checks stay first-class before any real mutation.",
    metrics: [
      { label: "Panels", value: "Test mode" },
      { label: "Reactions", value: "Queued" },
      { label: "Hierarchy", value: "Checked" },
    ],
    stages: ["Build panel", "Check roles", "Publish", "Repair", "Prove mutation"],
    tools: ["Panel preview", "Hierarchy guard", "Repair queue"],
  },
  {
    id: "safety",
    title: "Safety Doctor",
    href: "/admin/automod",
    moduleIds: ["automod", "moderation", "doctor"],
    theme: "safety",
    status: "needs-proof",
    summary: "Test rules, run permission Doctor, inspect escalation, and prove moderation executors safely.",
    primaryFact: "Planning and test mode paths exist; live moderation actions still need narrow proof.",
    actionLabel: "Open safety studio",
    proof: "Every safety action must keep rate limits, permission preflight, hierarchy, and audit logs visible.",
    metrics: [
      { label: "Rules", value: "Test mode" },
      { label: "Cases", value: "Planned" },
      { label: "Live action", value: "Needs proof" },
    ],
    stages: ["Simulate", "Detect", "Escalate", "Log case", "Execute safely"],
    tools: ["Rule simulator", "Escalation ladder", "Case log"],
  },
  {
    id: "readiness",
    title: "Server Readiness",
    href: "/admin/guilds",
    moduleIds: ["guilds", "channels"],
    theme: "readiness",
    status: "watch",
    summary: "Keep guild, channel, role, webhook, and permission context fresh before owners publish anything.",
    primaryFact: "Cached Discord context is visible; keep raw ids secondary and copy-only.",
    actionLabel: "Open server readiness",
    proof: "Sync and Doctor should stay ahead of every live route.",
    metrics: [
      { label: "Guild cache", value: "Ready" },
      { label: "Channels", value: "Synced" },
      { label: "Doctor", value: "Watch" },
    ],
    stages: ["Pick guild", "Sync channels", "Review roles", "Run Doctor"],
    tools: ["Guild switcher", "Permission matrix", "Channel readiness"],
  },
  {
    id: "ops",
    title: "Trust + Ops",
    href: "/admin/settings",
    moduleIds: ["settings", "webhooks", "backups", "logs", "music", "birthdays"],
    theme: "ops",
    status: "watch",
    summary: "Quiet system controls for access, posting identities, backups, privacy, logs, and later community modules.",
    primaryFact: "These routes should support daily work without competing with the mission studios.",
    actionLabel: "Open ops settings",
    proof: "Backups and audit logs are real safety surfaces; music and birthdays remain scoped honestly.",
    metrics: [
      { label: "Backups", value: "Ready" },
      { label: "Webhooks", value: "Watch" },
      { label: "Later modules", value: "Planning" },
    ],
    stages: ["Access", "Posting identity", "Audit logs", "Backups", "Privacy"],
    tools: ["Webhook registry", "Backup checks", "Retention controls"],
  },
];

export const taskFlows: TaskFlow[] = [
  {
    id: "get-ready",
    label: "Get Ready",
    title: "Get the bot ready",
    description: "Connect the server, sync Discord context, run Doctor, and keep live posting gated.",
    href: "/admin/guilds",
    studioIds: ["readiness"],
    moduleIds: ["guide", "guilds", "channels", "doctor"],
  },
  {
    id: "member-setup",
    label: "Member Setup",
    title: "Set up member experience",
    description: "Welcome flow, translation, events, and roles grouped around what members actually touch.",
    href: "/admin/onboarding",
    studioIds: ["welcome", "translation", "events", "roles"],
    moduleIds: ["reaction-roles"],
  },
  {
    id: "community-tools",
    label: "Community Tools",
    title: "Run community tools",
    description: "Tickets, giveaways, polls, automod, and moderation without exposing unfinished internals first.",
    href: "/admin/tickets",
    studioIds: ["tickets", "polls", "commands", "safety"],
    moduleIds: [],
  },
  {
    id: "review-settings",
    label: "Review + Settings",
    title: "Review and settings",
    description: "Logs, webhooks, backups, access, privacy, and quieter system controls.",
    href: "/admin/settings",
    studioIds: ["webhooks", "ops"],
    moduleIds: ["logs", "backups", "settings"],
  },
];

export const studioIcons: Record<StudioTheme, LucideIcon> = {
  translation: LanguagesIcon,
  calendar: CalendarDaysIcon,
  identity: RadioTowerIcon,
  lifecycle: GiftIcon,
  intake: TicketIcon,
  roles: UserRoundCogIcon,
  safety: ShieldCheckIcon,
  commands: CommandIcon,
  readiness: ShieldCheckIcon,
  ops: SettingsIcon,
};
