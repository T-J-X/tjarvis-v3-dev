import { StatusIcon, type ReadinessState } from "@/components/shared/status";

import styles from "./studio-workbench.module.css";

export type StudioWorkflowStep = {
  label: string;
  detail: string;
  state?: ReadinessState;
};

export function StudioWorkflowStrip({
  label,
  steps,
}: {
  label: string;
  steps: StudioWorkflowStep[];
}) {
  return (
    <div className={styles.workflowStrip} aria-label={label}>
      {steps.map((step, index) => (
        <span className={styles.workflowStep} key={step.label}>
          <StatusIcon state={step.state ?? "ready"} />
          <b>{index + 1}. {step.label}</b>
          <small>{step.detail}</small>
        </span>
      ))}
    </div>
  );
}

export function StudioLifecyclePreview({
  label,
  steps,
}: {
  label: string;
  steps: StudioWorkflowStep[];
}) {
  return (
    <div className={styles.lifecyclePreview} aria-label={label}>
      {steps.map((step) => (
        <span className={styles.lifecycleStep} key={step.label}>
          <StatusIcon state={step.state ?? "watch"} />
          <small>
            <b>{step.label}</b>
            <br />
            {step.detail}
          </small>
        </span>
      ))}
    </div>
  );
}
