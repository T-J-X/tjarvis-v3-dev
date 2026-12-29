import Link from "next/link";
import { ChevronDownIcon, RefreshCwIcon, SettingsIcon, TicketIcon, ShieldCheckIcon, ActivityIcon } from "lucide-react";

import { Button } from "@/components/ui/button";
import type { AdminSession } from "@/lib/admin-auth";
import { sessionIdentity } from "./session-identity";
import { Avatar, AvatarFallback } from "@/components/ui/avatar";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";

export function OwnerMenu({ session, compact = false }: { session: AdminSession; compact?: boolean }) {
  const account = sessionIdentity(session);
  if (!account) return null;

  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button
          variant="ghost"
          className="account-trigger gap-2 px-2.5"
          aria-label={`Account menu for ${account.name}`}
          data-testid={compact ? "account-menu-compact" : "account-menu"}
        >
          <Avatar className="size-7" aria-hidden>
            <AvatarFallback className="text-xs font-bold">{account.initials}</AvatarFallback>
          </Avatar>
          {!compact && (
            <>
              <span className="max-w-28 truncate font-semibold" dir="auto">{account.name}</span>
              <ChevronDownIcon className="size-4 text-muted-foreground ml-1" />
            </>
          )}
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" sideOffset={8} className="account-menu w-64">
        <DropdownMenuLabel className="font-normal">
          <div className="flex flex-col space-y-1">
            <p className="text-base font-semibold wrap-anywhere" dir="auto">{account.name}</p>
            <p className="text-sm text-muted-foreground">{account.role} · {account.label}</p>
          </div>
        </DropdownMenuLabel>
        <DropdownMenuSeparator />
        <DropdownMenuItem asChild>
          <Link href="/admin/channels">
            <RefreshCwIcon className="mr-2 size-4" />
            <span>Sync Discord Data</span>
          </Link>
        </DropdownMenuItem>
        <DropdownMenuItem asChild>
          <Link href="/admin/tickets/studio">
            <TicketIcon className="mr-2 size-4" />
            <span>Tickets</span>
          </Link>
        </DropdownMenuItem>
        <DropdownMenuItem asChild>
          <Link href="/admin/settings">
            <ShieldCheckIcon className="mr-2 size-4" />
            <span>Access and roles</span>
          </Link>
        </DropdownMenuItem>
        <DropdownMenuItem asChild>
          <Link href="/admin/logs">
            <ActivityIcon className="mr-2 size-4" />
            <span>Activity Logs</span>
          </Link>
        </DropdownMenuItem>
        <DropdownMenuSeparator />
        <DropdownMenuItem asChild>
          <Link href="/admin/user-settings">
            <SettingsIcon className="mr-2 size-4" />
            <span>User Settings</span>
          </Link>
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
