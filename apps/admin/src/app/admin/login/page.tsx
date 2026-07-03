import {
  ArrowRightIcon,
  CheckCircle2Icon,
  LockKeyholeIcon,
  ShieldCheckIcon,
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
  CardFooter,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import styles from "./login-page.module.css";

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

  return (
    <main className={styles.page}>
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
                Sign in to the admin console.
              </h1>
            </CardTitle>
            <CardDescription className={styles.description}>
              Use Discord to prove owner or admin-role access before opening protected controls, Rust-backed receipts,
              and live-proof surfaces.
            </CardDescription>
          </div>
        </CardHeader>

        <CardContent className={styles.content}>
          {signedOut ? (
            <Alert className={cn(styles.notice, styles.noticeSuccess)} role="status">
              <CheckCircle2Icon />
              <AlertDescription>Signed out. The admin session was cleared on this device.</AlertDescription>
            </Alert>
          ) : null}

          {denied ? (
            <Alert className={cn(styles.notice, styles.noticeWarning)}>
              <LockKeyholeIcon />
              <AlertDescription>Discord login did not complete. Try again when you are ready.</AlertDescription>
            </Alert>
          ) : null}

          <div className={styles.actions}>
            <Button asChild size="lg">
              <a
                href={loginHref}
                aria-label="Continue with Discord admin login"
                data-testid="discord-login-start"
              >
                <ShieldCheckIcon data-icon="inline-start" />
                Continue with Discord
                <ArrowRightIcon data-icon="inline-end" />
              </a>
            </Button>
            <Button asChild variant="outline" size="lg">
              <a href={returnTo} data-testid="discord-login-back">
                Back to console
              </a>
            </Button>
          </div>
        </CardContent>

        <CardFooter className={styles.footer}>
          <dl className={styles.proofList}>
            <div>
              <dt>Session</dt>
              <dd>HttpOnly Rust session cookie</dd>
            </div>
            <div>
              <dt>Guild</dt>
              <dd>{guildId}</dd>
            </div>
            <div>
              <dt>Return</dt>
              <dd>{returnTo}</dd>
            </div>
          </dl>
        </CardFooter>
      </Card>
    </main>
  );
}
