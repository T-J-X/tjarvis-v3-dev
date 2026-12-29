"use client";

import * as React from "react";
import { useRouter } from "next/navigation";
import { ActivityIcon, ClipboardCheckIcon, HomeIcon, LayoutGridIcon, MenuIcon, RadioTowerIcon, SearchIcon, UserIcon } from "lucide-react";

import type { AdminOverview } from "@/lib/admin-types";
import { Command, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList } from "@/components/ui/command";
import { Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle, SheetTrigger } from "@/components/ui/sheet";
import { taskFlows } from "@/components/data/modules-data";
import { ownerTasksForFlow } from "@/components/data/route-helpers";
import { overviewNote, routeCheck } from "@/components/console/overview-readiness";
import { cn } from "@/lib/utils";
import glass from "./navigation-glass.module.css";
import { BrandOrbit } from "./brand";
import styles from "./module-drawer.module.css";

// These real destinations are outside the task flows, including pages otherwise
// only linked by the desktop sidebar.
const pages = [
  { title: "Overview", href: "/admin", icon: HomeIcon },
  { title: "Modules", href: "/admin/modules", icon: LayoutGridIcon },
  { title: "Publishing Bank", href: "/admin/publishing", icon: RadioTowerIcon },
  { title: "Proof Queue", href: "/admin/proof-queue", icon: ClipboardCheckIcon },
  { title: "Analytics", href: "/admin/analytics", icon: ActivityIcon },
  { title: "User Settings", href: "/admin/user-settings", icon: UserIcon },
];
const groups = taskFlows.map((flow) => ({ flow, tasks: ownerTasksForFlow(flow) }));

function matchTask(value: string, query: string, keywords: string[] = []) {
  const text = [value, ...keywords].join(" ").toLowerCase();
  return query.trim().toLowerCase().split(/\s+/).every((word) => text.includes(word)) ? 1 : 0;
}

export function ModuleDrawer({ overview, trigger }: {
  overview: AdminOverview;
  trigger: "search" | "menu" | "button";
}) {
  const router = useRouter();
  const [open, setOpen] = React.useState(false);
  const button = React.useRef<HTMLButtonElement>(null);
  const heading = React.useRef<HTMLHeadingElement>(null);
  const touchMenu = React.useRef(false);

  React.useEffect(() => {
    if (trigger === "button" && !open) return;
    const shortcut = (event: KeyboardEvent) => {
      if (event.defaultPrevented || event.isComposing || !(event.metaKey || event.ctrlKey)
        || event.key.toLowerCase() !== "k") return;
      // Only the visible launcher may open search. Leave other dialogs alone.
      if (!open && (!button.current?.getClientRects().length
        || document.querySelector('[role="dialog"][data-state="open"], [role="alertdialog"][data-state="open"]'))) return;
      event.preventDefault();
      touchMenu.current = false;
      setOpen((previous) => !previous);
    };
    // Capture while open so cmdk cannot consume Ctrl+K as its previous-item key.
    document.addEventListener("keydown", shortcut, { capture: open });
    return () => document.removeEventListener("keydown", shortcut, { capture: open });
  }, [trigger, open]);

  function navigate(href: string) {
    setOpen(false);
    router.push(href);
  }

  return (
    <Sheet open={open} onOpenChange={setOpen}>
      <SheetTrigger asChild>
        <button ref={button} type="button" className={styles[trigger]}
          onPointerDown={(event) => { touchMenu.current = trigger === "menu" && event.pointerType === "touch"; }}
          onKeyDown={() => { touchMenu.current = false; }}
          aria-label={trigger === "menu" ? "Search modules" : trigger === "search" ? "Search modules and studios" : undefined}
          aria-keyshortcuts={trigger === "button" ? undefined : "Control+K Meta+K"}>
          {trigger === "menu" ? <MenuIcon aria-hidden="true" /> : (
            <>
              <SearchIcon aria-hidden="true" />
              {trigger === "search" ? <>Search modules <kbd>Ctrl K</kbd></> : "Find a module"}
            </>
          )}
        </button>
      </SheetTrigger>
      <SheetContent side="left" className={cn(styles.sheet, glass.pane, glass.edge)} onOpenAutoFocus={(event) => {
        // On a phone the menu also serves as navigation. Keep the on-screen
        // keyboard out of the way until the user taps the search field.
        if (touchMenu.current && heading.current) {
          event.preventDefault();
          heading.current.focus({ preventScroll: true });
          touchMenu.current = false;
        }
      }}>
        <SheetHeader className={styles.heading}>
          <span className={styles.mark}><BrandOrbit /></span>
          <SheetTitle ref={heading} tabIndex={-1}>Server Navigation</SheetTitle>
          <SheetDescription dir="auto">{overview.guildName}</SheetDescription>
        </SheetHeader>
        <div className={glass.seam} aria-hidden="true" />
        <Command className={styles.command} label="Search modules and studios" filter={matchTask} loop>
          <CommandInput placeholder="Search pages or tasks" />
          <CommandList>
            <CommandEmpty>No results. Try a module name or a task.</CommandEmpty>
            <CommandGroup heading="Workspace">
              {pages.map(({ title, href, icon: Icon }) => (
                <CommandItem key={href} value={href} keywords={[title]} onSelect={() => navigate(href)}>
                  <Icon aria-hidden="true" />
                  <span>{title}</span>
                </CommandItem>
              ))}
            </CommandGroup>
            {groups.map(({ flow, tasks }) => (
              <CommandGroup heading={flow.label} key={flow.id}>
                {tasks.map((task) => {
                  const Icon = task.icon;
                  const check = routeCheck(overview, task.href);
                  return (
                    <CommandItem key={task.id} value={task.href} onSelect={() => navigate(task.href)}
                      keywords={[flow.label, task.title, task.description, task.source, check?.label ?? ""]}>
                      <Icon aria-hidden="true" />
                      <span>{task.title}</span>
                      {check && (
                        <span className={styles.check} data-check={check.state} title={overviewNote(check.detail)}>
                          {check.label}
                        </span>
                      )}
                    </CommandItem>
                  );
                })}
              </CommandGroup>
            ))}
          </CommandList>
        </Command>
      </SheetContent>
    </Sheet>
  );
}
