import type { ReactNode } from "react";
import glass from "@/components/shell/navigation-glass.module.css";
import panel from "./section-panel.module.css";

// The page heading and account stay in PageHeader above this light task surface.
export function TaskBanner({
  title,
  detail,
  children,
}: {
  title: string;
  detail: ReactNode;
  children?: ReactNode;
}) {
  return (
    <section className={panel.surface}>
      <div className={panel.split}>
        <div className={panel.paper} data-console-banner>
          <div className={panel.headline}>
            <div>
              <h2 className={panel.task}>{title}</h2>
              <p>{detail}</p>
            </div>
            {children && <div className={panel.actions}>{children}</div>}
          </div>
        </div>
        <div className={glass.seam} aria-hidden="true" />
      </div>
    </section>
  );
}
