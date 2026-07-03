"use client";

import { CheckCircle2Icon } from "lucide-react";

import styles from "./login-page.module.css";

type LoginSessionToastProps = {
  signedOut: boolean;
};

export function LoginSessionToast({ signedOut }: LoginSessionToastProps) {
  if (!signedOut) {
    return null;
  }

  return (
    <div className={styles.sessionToast} role="status" aria-live="polite" data-testid="login-session-toast">
      <CheckCircle2Icon aria-hidden="true" />
      <span>
        <strong>Signed out</strong>
        <small>The admin session was cleared on this device.</small>
      </span>
    </div>
  );
}
