"use client";

import * as React from "react";
import type { AdminOverview } from "@/lib/admin-types";
import { RadioTowerIcon } from "lucide-react";
import { toast } from "sonner";
import styles from "./overview-page.module.css";

const bankedConfigs = [
  { id: "events", name: "Events Studio", status: "live", icon: RadioTowerIcon },
  { id: "translations", name: "Translation Mesh", status: "test", icon: RadioTowerIcon },
] as const;

type PublishingPageProps = { overview: AdminOverview };

export function PublishingPage(_props: PublishingPageProps) {
  const [pendingPublishingMode, setPendingPublishingMode] = React.useState<string | null>(null);
  const [bankModeById, setBankModeById] = React.useState<Record<string, "live" | "test">>({});
  const pendingTimerRef = React.useRef<number | null>(null);

  React.useEffect(() => {
    const seedState = Object.fromEntries(
      bankedConfigs.map((config) => [config.id, config.status === "live" ? "live" : "test"] as const)
    );
    if (typeof window !== "undefined") {
      try {
        const stored = window.localStorage.getItem("tjarvis-publishing-modes");
        if (stored) {
          const parsed = JSON.parse(stored);
          if (typeof parsed === "object" && parsed !== null) {
            const sanitizedModeById = Object.entries(parsed)
              .reduce<Record<string, "live" | "test">>((acc, [key, value]) => {
                if (value === "live" || value === "test") {
                  acc[key] = value;
                }
                return acc;
              }, {});
            setBankModeById({ ...seedState, ...sanitizedModeById });
            return;
          }
          return;
        }
      } catch {
        // localStorage state intentionally optional
      }
    }
    setBankModeById(seedState);
  }, []);

  React.useEffect(() => {
    if (typeof window !== "undefined" && Object.keys(bankModeById).length > 0) {
      window.localStorage.setItem("tjarvis-publishing-modes", JSON.stringify(bankModeById));
    }
  }, [bankModeById]);

  const handleModeChange = (configName: string, configId: string, nextMode: "live" | "test") => {
    if (pendingPublishingMode || bankModeById[configId] === nextMode) {
      return;
    }
    const toastId = `publishing-mode-${configId}`;
    if (pendingTimerRef.current) {
      window.clearTimeout(pendingTimerRef.current);
      pendingTimerRef.current = null;
    }
    setPendingPublishingMode(configId);
    toast.loading(`Applying ${nextMode === "live" ? "live" : "test"} mode for ${configName}...`, {
      id: toastId,
    });
    pendingTimerRef.current = window.setTimeout(() => {
      setBankModeById((current) => ({ ...current, [configId]: nextMode }));
      setPendingPublishingMode((current) => (current === configId ? null : current));
      toast.success(`${configName} is now in ${nextMode === "live" ? "Live" : "Test"} mode.`, {
        id: toastId,
      });
      pendingTimerRef.current = null;
    }, 650);
  };

  React.useEffect(() => {
    return () => {
      if (pendingTimerRef.current) {
        window.clearTimeout(pendingTimerRef.current);
      }
    };
  }, []);

  return (
    <div className={styles.workspace}>
      <section className={styles.hero}>
        <div>
          <h2>Publishing & Live Discord</h2>
          <p>
            Manage banked configurations. After setting a Studio to live, it is banked here, allowing you to quickly revert to Test mode or review live routes.
          </p>
        </div>
      </section>

      <section className={styles.grid}>
        {bankedConfigs.map((config) => {
          const currentMode = bankModeById[config.id] ?? config.status;
          return (
            <div
              key={config.id}
              data-slot="card"
              data-size="sm"
              className="group/card flex flex-col gap-(--card-spacing) overflow-hidden rounded-xl bg-card py-(--card-spacing) text-sm text-card-foreground ring-1 ring-foreground/10 [--card-spacing:--spacing(4)] has-data-[slot=card-footer]:pb-0 has-[>img:first-child]:pt-0 data-[size=sm]:[--card-spacing:--spacing(3)] data-[size=sm]:has-data-[slot=card-footer]:pb-0 *:[img:first-child]:rounded-t-xl *:[img:last-child]:rounded-b-xl studio-publish-bar"
            >
              <div
                data-slot="card-header"
                className="group/card-header @container/card-header grid auto-rows-min items-start gap-1 rounded-t-xl px-(--card-spacing) has-data-[slot=card-action]:grid-cols-[1fr_auto] has-data-[slot=card-description]:grid-rows-[auto_auto] [.border-b]:pb-(--card-spacing)"
              >
                <span className={`module-icon ${currentMode === "live" ? "state-ready" : "state-test-mode"}`}>
                  <config.icon className="size-6" />
                </span>
                <div>
                  <div data-slot="card-title" className="font-heading text-base leading-snug font-medium group-data-[size=sm]/card:text-sm">
                    {config.name}
                  </div>
                  <div data-slot="card-description" className="text-sm text-muted-foreground">
                    Choose whether Studio actions stay as saved previews or post to Discord.
                  </div>
                </div>
                <div data-slot="card-action" className="col-start-2 row-span-2 row-start-1 self-start justify-self-end">
                  <span
                    data-slot="badge"
                    data-variant="outline"
                    className={`group/badge inline-flex h-5 w-fit shrink-0 items-center justify-center gap-1 overflow-hidden rounded-4xl border px-2 py-0.5 text-xs font-medium whitespace-nowrap transition-all border-border text-foreground status-badge ${currentMode === "live" ? "state-teal" : ""}`}
                  >
                    {currentMode === "live" ? "Live Discord" : "Test Mode"}
                  </span>
                </div>
              </div>
              <div data-slot="card-content" className="px-(--card-spacing)">
                <div
                  dir="ltr"
                  role="radiogroup"
                  data-slot="toggle-group"
                  data-variant="outline"
                  data-size="sm"
                  data-spacing="2"
                  data-orientation="horizontal"
                  className="group/toggle-group flex w-fit flex-row items-center gap-[--spacing(var(--gap))] rounded-lg data-[size=sm]:rounded-[min(var(--radius-md),10px)] data-vertical:flex-col data-vertical:items-stretch studio-publish-toggle"
                  aria-label={`${config.name} publishing mode`}
                  tabIndex={0}
                  style={{ outline: "none", "--gap": "2" } as React.CSSProperties}
                >
                  {pendingPublishingMode === config.id ? (
                    <p className="text-xs text-muted-foreground mr-2">Updating mode...</p>
                  ) : null}
                  <button
                    type="button"
                    data-state={currentMode === "test" ? "on" : "off"}
                    role="radio"
                    aria-checked={currentMode === "test"}
                    data-slot="toggle-group-item"
                    data-variant="outline"
                    data-size="sm"
                    data-spacing="2"
                    className="shrink-0 group/toggle inline-flex items-center justify-center gap-1 font-medium whitespace-nowrap transition-all outline-none hover:text-foreground focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:pointer-events-none disabled:opacity-50 aria-pressed:bg-muted data-[state=on]:bg-muted border border-input bg-transparent hover:bg-muted h-7 min-w-7 rounded-[min(var(--radius-md),12px)] px-2.5 text-[0.8rem]"
                    tabIndex={-1}
                    disabled={pendingPublishingMode === config.id || (currentMode === "test")}
                    onClick={() => handleModeChange(config.name, config.id, "test")}
                  >
                    Test mode
                  </button>
                  <button
                    type="button"
                    data-state={currentMode === "live" ? "on" : "off"}
                    role="radio"
                    aria-checked={currentMode === "live"}
                    data-slot="toggle-group-item"
                    data-variant="outline"
                    data-size="sm"
                    data-spacing="2"
                    className="shrink-0 group/toggle inline-flex items-center justify-center gap-1 font-medium whitespace-nowrap transition-all outline-none hover:text-foreground focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:pointer-events-none disabled:opacity-50 aria-pressed:bg-muted data-[state=on]:bg-muted border border-input bg-transparent hover:bg-muted h-7 min-w-7 rounded-[min(var(--radius-md),12px)] px-2.5 text-[0.8rem]"
                    tabIndex={-1}
                    disabled={pendingPublishingMode === config.id || (currentMode === "live")}
                    onClick={() => handleModeChange(config.name, config.id, "live")}
                  >
                    Live Discord
                  </button>
                </div>
                <p className="studio-publish-detail text-xs text-muted-foreground mt-3">
                  {currentMode === "live"
                    ? "Live Discord is armed and the Rust bot API is responding."
                    : "Studio actions are saved as previews without live Discord output."}
                </p>
              </div>
            </div>
          );
        })}
      </section>
    </div>
  );
}
