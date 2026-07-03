import Link from "next/link";
import type * as React from "react";

import { StatusPill, statusClass, statusLabel, type ReadinessState } from "@/components/shared/status";
import { cn } from "@/lib/utils";

type ModuleCardItem = {
  id: string;
  title: string;
  category: string;
  href: string;
  icon: React.ComponentType<React.SVGProps<SVGSVGElement>>;
  status: ReadinessState;
  benefit: string;
};

export function ModuleDockLink({ item, onSelect }: { item: ModuleCardItem; onSelect: () => void }) {
  const Icon = item.icon;
  return (
    <Link href={item.href} className="module-dock-link" onClick={onSelect}>
      <span className={cn("module-icon", statusClass(item.status))}>
        <Icon />
      </span>
      <span>
        <strong>{item.title}</strong>
        <small>{item.benefit}</small>
      </span>
      <StatusPill state={item.status}>{statusLabel(item.status)}</StatusPill>
    </Link>
  );
}

export function ModuleCard({ item }: { item: ModuleCardItem }) {
  const Icon = item.icon;
  return (
    <Link href={item.href} className="module-card">
      <span className={cn("module-icon", statusClass(item.status))}>
        <Icon />
      </span>
      <span className="module-card-copy">
        <small>{item.category}</small>
        <strong>{item.title}</strong>
        <em>{item.benefit}</em>
      </span>
      <StatusPill state={item.status}>{statusLabel(item.status)}</StatusPill>
    </Link>
  );
}

