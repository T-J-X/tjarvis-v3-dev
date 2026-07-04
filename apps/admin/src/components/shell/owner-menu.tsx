import Link from "next/link";
import { ChevronDownIcon, RefreshCwIcon, SettingsIcon, TicketIcon, ShieldCheckIcon, ActivityIcon } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Avatar, AvatarFallback } from "@/components/ui/avatar";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";

export function OwnerMenu() {
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button variant="outline" className="gap-2 px-2.5">
          <Avatar className="size-6">
            <AvatarFallback className="text-[10px]">TJX</AvatarFallback>
          </Avatar>
          <span className="font-semibold">TJX</span>
          <ChevronDownIcon className="size-4 text-muted-foreground ml-1" />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="w-56">
        <DropdownMenuLabel className="font-normal">
          <div className="flex flex-col space-y-1">
            <p className="text-sm font-medium leading-none">TJX</p>
            <p className="text-xs leading-none text-muted-foreground">owner@tjarvis</p>
          </div>
        </DropdownMenuLabel>
        <DropdownMenuSeparator />
        <DropdownMenuItem asChild>
          <Link href="/admin/channels">
            <RefreshCwIcon className="mr-2 size-4" />
            <span>Sync Discord Data</span>
          </Link>
        </DropdownMenuItem>
        <DropdownMenuSeparator />
        <DropdownMenuItem asChild>
          <Link href="/admin/tickets/studio">
            <TicketIcon className="mr-2 size-4" />
            <span>Tickets</span>
          </Link>
        </DropdownMenuItem>
        <DropdownMenuItem asChild>
          <Link href="/admin/roles">
            <ShieldCheckIcon className="mr-2 size-4" />
            <span>RBAC & Roles</span>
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
