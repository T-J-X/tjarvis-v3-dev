import Link from "next/link";
import { ChevronDownIcon } from "lucide-react";

import { Button } from "@/components/ui/button";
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
        <Button variant="outline">
          Actions
          <ChevronDownIcon data-icon="inline-end" />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end">
        <DropdownMenuLabel>Owner actions</DropdownMenuLabel>
        <DropdownMenuSeparator />
        <DropdownMenuItem asChild>
          <Link href="/admin/doctor">Run Doctor</Link>
        </DropdownMenuItem>
        <DropdownMenuItem asChild>
          <Link href="/admin/modules">Open Modules</Link>
        </DropdownMenuItem>
        <DropdownMenuItem asChild>
          <Link href="/admin/backups">Review Backups</Link>
        </DropdownMenuItem>
        <DropdownMenuItem asChild>
          <Link href="/admin/logs">Activity Logs</Link>
        </DropdownMenuItem>
        <DropdownMenuItem asChild>
          <Link href="/admin/user-settings">User Settings</Link>
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

