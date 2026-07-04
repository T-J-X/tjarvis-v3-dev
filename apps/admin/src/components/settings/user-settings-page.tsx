import * as React from "react";
import Link from "next/link";

import type { AdminOverview } from "@/lib/admin-types";
import { cn } from "@/lib/utils";
import { Avatar, AvatarFallback } from "@/components/ui/avatar";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from "@/components/ui/card";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { StatusPill } from "@/components/shared/status";

import styles from "./settings-page.module.css";

export function UserSettingsPage({ overview }: { overview: AdminOverview }) {
  const [density, setDensity] = React.useState("comfortable");
  const [motionLevel, setMotionLevel] = React.useState("subtle");
  const [landing, setLanding] = React.useState("console");

  React.useEffect(() => {
    if (typeof window !== "undefined") {
      setDensity(localStorage.getItem("tjarvis-density") || "comfortable");
      setMotionLevel(localStorage.getItem("tjarvis-motion") || "subtle");
      setLanding(localStorage.getItem("tjarvis-landing") || "console");
    }
  }, []);

  const saveSetting = (key: string, value: string, setter: (val: string) => void) => {
    setter(value);
    if (typeof window !== "undefined") {
      localStorage.setItem(key, value);
    }
  };

  return (
    <div className={styles.workspace}>
      <section className={styles.hero}>
        <div>
          <h2>Owner settings</h2>
          <p>
            Tune how the admin console feels while keeping Discord publishing and proof gates visible.
          </p>
        </div>
        <div className={styles.profileCard}>
          <Avatar size="lg" className={styles.brandAvatar}>
            <AvatarFallback>TJX</AvatarFallback>
          </Avatar>
          <span>
            <strong>TJX</strong>
            <small>{overview.guildName}</small>
          </span>
          <StatusPill state={overview.writeMode === "live" ? "ready" : "test-mode"}>
            {overview.writeMode === "live" ? "Live Discord" : "Test mode"}
          </StatusPill>
          <div className={styles.profileFacts}>
            <span>
              <b>Owner</b>
              <small>TJX</small>
            </span>
            <span>
              <b>Data</b>
              <small>{overview.apiMode === "rust" ? "Rust API" : "Preview"}</small>
            </span>
          </div>
        </div>
      </section>

      <section className={styles.grid}>
        <Card className={styles.card}>
          <CardHeader>
            <CardTitle>Console density</CardTitle>
            <CardDescription>Choose how tight the owner console feels on repeated daily use.</CardDescription>
          </CardHeader>
          <CardContent>
            <ToggleGroup
              type="single"
              value={density}
              onValueChange={(value) => value && saveSetting("tjarvis-density", value, setDensity)}
              variant="outline"
              className={styles.toggle}
              aria-label="Console density"
            >
              <ToggleGroupItem value="compact">Compact</ToggleGroupItem>
              <ToggleGroupItem value="comfortable">Comfortable</ToggleGroupItem>
              <ToggleGroupItem value="spacious">Spacious</ToggleGroupItem>
            </ToggleGroup>
            <PreferencePreview kind="density" value={density} />
          </CardContent>
        </Card>

        <Card className={styles.card}>
          <CardHeader>
            <CardTitle>Motion</CardTitle>
            <CardDescription>Keep animation useful and quick, with a quieter option when needed.</CardDescription>
          </CardHeader>
          <CardContent>
            <ToggleGroup
              type="single"
              value={motionLevel}
              onValueChange={(value) => value && saveSetting("tjarvis-motion", value, setMotionLevel)}
              variant="outline"
              className={styles.toggle}
              aria-label="Motion level"
            >
              <ToggleGroupItem value="reduced">Reduced</ToggleGroupItem>
              <ToggleGroupItem value="subtle">Subtle</ToggleGroupItem>
              <ToggleGroupItem value="crisp">Crisp</ToggleGroupItem>
            </ToggleGroup>
            <PreferencePreview kind="motion" value={motionLevel} />
          </CardContent>
        </Card>

        <Card className={styles.card}>
          <CardHeader>
            <CardTitle>Default landing</CardTitle>
            <CardDescription>Pick the first surface after opening the admin console.</CardDescription>
          </CardHeader>
          <CardContent>
            <ToggleGroup
              type="single"
              value={landing}
              onValueChange={(value) => value && saveSetting("tjarvis-landing", value, setLanding)}
              variant="outline"
              className={styles.toggle}
              aria-label="Default landing"
            >
              <ToggleGroupItem value="console">Console</ToggleGroupItem>
              <ToggleGroupItem value="modules">Modules</ToggleGroupItem>
              <ToggleGroupItem value="settings">Settings</ToggleGroupItem>
            </ToggleGroup>
            <PreferencePreview kind="landing" value={landing} />
          </CardContent>
        </Card>

        <Card className={cn(styles.card, styles.wideCard)}>
          <CardHeader>
            <CardTitle>Access and session</CardTitle>
            <CardDescription>Owner identity, Discord session state, and safe-mode posture.</CardDescription>
          </CardHeader>
          <CardContent className={styles.summary}>
            <span className={styles.summaryCell}>
              <b>Owner</b>
              <small>TJX</small>
            </span>
            <span className={styles.summaryCell}>
              <b>Guild</b>
              <small>{overview.guildName}</small>
            </span>
            <span className={styles.summaryCell}>
              <b>Mode</b>
              <small>{overview.writeMode === "live" ? "Live Discord" : "Test mode protected"}</small>
            </span>
            <span className={styles.summaryCell}>
              <b>Data</b>
              <small>{overview.apiMode === "rust" ? "Server" : "Preview"}</small>
            </span>
          </CardContent>
          <CardFooter className="home-card-actions">
            <Button disabled>Previewing locally</Button>
            <Button asChild variant="outline">
              <Link href="/admin/settings">Open system settings</Link>
            </Button>
          </CardFooter>
        </Card>
      </section>
    </div>
  );
}

function PreferencePreview({ kind, value }: { kind: "density" | "motion" | "landing"; value: string }) {
  const rows =
    kind === "density"
      ? ["Proof checklist", "Discord preview", "Recent receipts"]
      : kind === "motion"
        ? ["Route pulse", "Receipt appears", "Sidebar glow"]
        : ["Overview", "Modules", "Settings"];

  return (
    <div className={styles.preferencePreview} data-kind={kind} data-value={value} aria-hidden="true">
      <span />
      <div>
        {rows.map((row) => (
          <i key={row}>{row}</i>
        ))}
      </div>
    </div>
  );
}
