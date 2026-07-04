import type { SVGProps } from "react";
import {
  ArrowRightIcon,
  LockKeyholeIcon,
} from "lucide-react";

import {
  discordLoginHref,
  firstSearchParam,
  isTruthySearchFlag,
  normalizeAdminReturnTo,
} from "@/lib/admin-auth";
import { mockAdminOverview } from "@/lib/mock-admin-data";
import { cn } from "@/lib/utils";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import { Separator } from "@/components/ui/separator";
import { LoginSessionToast } from "./login-session-toast";
import styles from "./login-page.module.css";

const ADMIN_LOGIN_ENV_PREFIX = "[admin-login-startup]";
const ADMIN_LOGIN_ENV_REPORT = {
  hasDevLoginUsername: Boolean(process.env.TJARVIS_ADMIN_DEV_LOGIN_USERNAME?.trim()),
  hasDevLoginPassword: Boolean(process.env.TJARVIS_ADMIN_DEV_LOGIN_PASSWORD?.trim()),
  usernameLength: (process.env.TJARVIS_ADMIN_DEV_LOGIN_USERNAME ?? "").trim().length,
  passwordLength: (process.env.TJARVIS_ADMIN_DEV_LOGIN_PASSWORD ?? "").trim().length,
};

console.info(`${ADMIN_LOGIN_ENV_PREFIX} environment`, {
  ...ADMIN_LOGIN_ENV_REPORT,
  configured: ADMIN_LOGIN_ENV_REPORT.hasDevLoginUsername && ADMIN_LOGIN_ENV_REPORT.hasDevLoginPassword,
  timestamp: new Date().toISOString(),
});

type AdminLoginPageProps = {
  searchParams?: Promise<Record<string, string | string[] | undefined>>;
};

export const metadata = {
  title: "Sign in | TJARVIS V3 Admin",
};

export default async function AdminLoginPage({ searchParams }: AdminLoginPageProps) {
  const params = (await searchParams) ?? {};
  const guildId = firstSearchParam(params.guild_id) ?? mockAdminOverview.guildId;
  const returnTo = normalizeAdminReturnTo(firstSearchParam(params.return_to));
  const signedOut = isTruthySearchFlag(params.signed_out);
  const denied = firstSearchParam(params.error);
  const loginHref = discordLoginHref(guildId, returnTo);
  const devLoginEnabled = Boolean(
    process.env.TJARVIS_ADMIN_DEV_LOGIN_USERNAME?.trim() &&
      process.env.TJARVIS_ADMIN_DEV_LOGIN_PASSWORD?.trim(),
  );

  return (
    <main className={styles.page}>
      <LoginSessionToast signedOut={signedOut} />
      <Card className={styles.panel} aria-labelledby="login-title">
        <CardHeader className={styles.header}>
          <div className={styles.brand}>
            <span className={styles.brandMark}>TJ</span>
            <span className={styles.brandText}>
              <strong>TJARVIS V3</strong>
              <small>{mockAdminOverview.guildName}</small>
            </span>
          </div>

          <div className={styles.copy}>
            <p className="context-label">Owner session</p>
            <CardTitle className={styles.titleFrame}>
              <h1 id="login-title" className={styles.title}>
                The last Discord bot you will ever need.
              </h1>
            </CardTitle>
            <CardDescription className={styles.description}>
              Custom Discord AIO — designed and built by{" "}
              <span className={styles.glitchName} aria-label="TJX">
                TJX
              </span>
            </CardDescription>
          </div>
        </CardHeader>

        <Separator className={styles.frostStrip} decorative />

        <CardContent className={styles.content}>
          {denied ? (
            <Alert className={cn(styles.notice, styles.noticeWarning)}>
              <LockKeyholeIcon />
              <AlertDescription>
                {denied === "dev"
                  ? "Developer credentials are invalid. Check your username and password and try again."
                  : "Discord login did not complete. Try again when you are ready."}
              </AlertDescription>
            </Alert>
          ) : null}

          <CardDescription className={styles.accessDescription}>
            Authenticate with Discord to unlock protected controls. First use grants owner access; role rules can be
            adjusted later in the admin panel.
          </CardDescription>

          {devLoginEnabled ? (
            <>
              <div className={styles.devLoginDivider} role="presentation" />
              <form
                className={styles.devLoginForm}
                action="/admin/auth/dev/login"
                method="post"
                autoComplete="off"
              >
                <input type="hidden" name="guild_id" value={guildId} />
                <input type="hidden" name="return_to" value={returnTo} />
                <label className={styles.devLoginLabel} htmlFor="admin-dev-username">
                  Dev username
                </label>
                <input
                  id="admin-dev-username"
                  name="dev_username"
                  autoComplete="off"
                  spellCheck={false}
                  placeholder="Developer username"
                  inputMode="text"
                  required
                  className={styles.devLoginInput}
                  type="text"
                />
                <label className={styles.devLoginLabel} htmlFor="admin-dev-password">
                  Dev password
                </label>
                <input
                  id="admin-dev-password"
                  name="dev_password"
                  autoComplete="new-password"
                  spellCheck={false}
                  placeholder="Developer password"
                  required
                  className={styles.devLoginInput}
                  type="password"
                />
                <Button type="submit" size="lg" className={styles.devLoginButton}>
                  Login with developer credentials
                </Button>
              </form>
            </>
          ) : null}

          <div className={styles.actions}>
            <Button asChild size="lg" radiant="discord">
              <a
                href={loginHref}
                aria-label="Verify with Discord admin login"
                data-testid="discord-login-start"
              >
                <DiscordLogoIcon data-icon="inline-start" data-discord-logo />
                Verify with Discord
                <ArrowRightIcon data-icon="inline-end" />
              </a>
            </Button>
            <Button asChild variant="outline" size="lg" radiant="primary">
              <a href={returnTo} data-testid="discord-login-back">
                Return to console
              </a>
            </Button>
          </div>
        </CardContent>
      </Card>
    </main>
  );
}

function DiscordLogoIcon(props: SVGProps<SVGSVGElement>) {
  return (
    <svg viewBox="0 0 127.14 96.36" aria-hidden="true" focusable="false" {...props}>
      <path
        fill="currentColor"
        d="M107.7 8.07A105.2 105.2 0 0 0 81.47 0a72.1 72.1 0 0 0-3.36 6.83 97.7 97.7 0 0 0-29.11 0A72.4 72.4 0 0 0 45.64 0 105.9 105.9 0 0 0 19.39 8.09C2.79 32.65-1.71 56.6.54 80.21a105.7 105.7 0 0 0 32.17 16.15 77.7 77.7 0 0 0 6.88-11.11 68.7 68.7 0 0 1-10.85-5.18c.91-.66 1.8-1.34 2.66-2.03a75.2 75.2 0 0 0 64.32 0c.87.71 1.76 1.39 2.66 2.03a68.5 68.5 0 0 1-10.87 5.19 77 77 0 0 0 6.88 11.1 105.2 105.2 0 0 0 32.2-16.14c2.64-27.36-4.51-51.09-18.89-72.15ZM42.45 65.69c-6.27 0-11.45-5.74-11.45-12.8s5.07-12.81 11.45-12.81c6.43 0 11.56 5.8 11.45 12.81 0 7.06-5.07 12.8-11.45 12.8Zm42.24 0c-6.27 0-11.45-5.74-11.45-12.8s5.07-12.81 11.45-12.81c6.43 0 11.56 5.8 11.45 12.81 0 7.06-5.02 12.8-11.45 12.8Z"
      />
    </svg>
  );
}
