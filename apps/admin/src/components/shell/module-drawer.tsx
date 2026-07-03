"use client";

import * as React from "react";
import { useRouter } from "next/navigation";
import { ArrowRightIcon, MenuIcon, SearchIcon } from "lucide-react";

import type { AdminOverview } from "@/lib/admin-types";
import { Button } from "@/components/ui/button";
import {
  Command,
  CommandEmpty,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
} from "@/components/ui/command";
import {
  Sheet,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
  SheetTrigger,
} from "@/components/ui/sheet";
import { taskFlows } from "@/components/data/modules-data";
import { ownerTasksForFlow } from "@/components/data/route-helpers";
import { StatusPill, statusClass, statusLabel } from "@/components/shared/status";
import { cn } from "@/lib/utils";

export function ModuleDrawer({
  enableShortcut = false,
  overview,
  trigger,
}: {
  enableShortcut?: boolean;
  overview: AdminOverview;
  trigger: "search" | "menu" | "button";
}) {
  const router = useRouter();
  const [drawerOpen, setDrawerOpen] = React.useState(false);
  const [searchValue, setSearchValue] = React.useState("");
  const flowsWithTasks = React.useMemo(
    () => taskFlows.map((flow) => ({ flow, tasks: ownerTasksForFlow(flow) })),
    []
  );
  const visibleFlows = React.useMemo(() => {
    const query = normalizeCommandText(searchValue);
    if (!query) {
      return flowsWithTasks;
    }

    return flowsWithTasks
      .map(({ flow, tasks }) => ({
        flow,
        tasks: tasks.filter((task) => commandTaskMatches(query, flow.label, task)),
      }))
      .filter(({ tasks }) => tasks.length > 0);
  }, [flowsWithTasks, searchValue]);
  const firstVisibleTask = visibleFlows[0]?.tasks[0];
  const visibleTaskCount = visibleFlows.reduce((total, { tasks }) => total + tasks.length, 0);
  const openTask = React.useCallback(
    (href: string) => {
      setSearchValue("");
      setDrawerOpen(false);
      router.push(href);
    },
    [router]
  );
  const updateDrawerOpen = React.useCallback((open: boolean) => {
    setDrawerOpen(open);
    if (!open) {
      setSearchValue("");
    }
  }, []);
  const handleInputKeyDown = React.useCallback(
    (event: React.KeyboardEvent<HTMLInputElement>) => {
      if (event.key !== "Enter" || !firstVisibleTask || !searchValue.trim()) {
        return;
      }

      event.preventDefault();
      openTask(firstVisibleTask.href);
    },
    [firstVisibleTask, openTask, searchValue]
  );

  React.useEffect(() => {
    if (!enableShortcut) {
      return;
    }

    const openFromKeyboard = (event: KeyboardEvent) => {
      if (event.defaultPrevented || event.key.toLowerCase() !== "k" || (!event.metaKey && !event.ctrlKey)) {
        return;
      }

      event.preventDefault();
      setDrawerOpen((open) => !open);
    };

    document.addEventListener("keydown", openFromKeyboard);
    return () => document.removeEventListener("keydown", openFromKeyboard);
  }, [enableShortcut]);

  return (
      <Sheet open={drawerOpen} onOpenChange={updateDrawerOpen}>
      <SheetTrigger asChild>
        {trigger === "search" ? (
          <button className="module-search" type="button" aria-label="Search modules and studios">
            <SearchIcon />
            <span>Search modules</span>
            <kbd>⌘K</kbd>
          </button>
        ) : trigger === "menu" ? (
          <Button size="icon-lg" variant="ghost" aria-label="Search modules">
            <MenuIcon data-icon="inline-start" />
          </Button>
        ) : (
          <Button variant="outline">
            Module Search
            <ArrowRightIcon data-icon="inline-end" />
          </Button>
        )}
      </SheetTrigger>
      <SheetContent side="left" className="module-sheet">
        <SheetHeader className="module-sheet-head">
          <SheetTitle>Search modules and studios</SheetTitle>
          <SheetDescription>
            Add a module, open a studio, or jump to the next owner workflow for {overview.guildName}.
          </SheetDescription>
        </SheetHeader>
        <Command className="task-command" shouldFilter={false}>
          <CommandInput
            onKeyDown={handleInputKeyDown}
            onValueChange={setSearchValue}
            placeholder="Search translation, roles, tickets, settings..."
            value={searchValue}
          />
          <CommandList>
            {visibleTaskCount === 0 ? <CommandEmpty>No task found.</CommandEmpty> : null}
            {visibleFlows.map(({ flow, tasks }) => (
              <CommandGroup heading={flow.label} key={flow.id}>
                {tasks.map((task) => {
                  const Icon = task.icon;
                  return (
                    <CommandItem
                      key={task.id}
                      value={`${flow.label} ${task.title} ${task.description} ${statusLabel(task.status)}`}
                      onSelect={() => openTask(task.href)}
                      className="task-command-item"
                    >
                      <span className={cn("module-icon", statusClass(task.status))}>
                        <Icon />
                      </span>
                      <span className="task-command-copy">
                        <strong>{task.title}</strong>
                        <small>{task.description}</small>
                      </span>
                      <StatusPill state={task.status}>{statusLabel(task.status)}</StatusPill>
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

function normalizeCommandText(value: string) {
  return value.trim().toLowerCase();
}

function commandTaskMatches(query: string, flowLabel: string, task: ReturnType<typeof ownerTasksForFlow>[number]) {
  const haystack = [
    flowLabel,
    task.title,
    task.description,
    task.href,
    task.source,
    statusLabel(task.status),
  ]
    .join(" ")
    .toLowerCase();

  return haystack.includes(query);
}
