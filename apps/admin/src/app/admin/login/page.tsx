import Link from "next/link";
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
import { Button } from "@/components/ui/button";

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
    <main className="login-page">
      <section className="login-panel" aria-labelledby="login-title">
        <div className="login-brand">
          <span className="login-brand-mark">TJ</span>
          <span>
            <strong>TJARVIS V3</strong>
            <small>{mockAdminOverview.guildName}</small>
          </span>
        </div>

        <div className="login-copy">
          <p className="context-label">Owner session</p>
          <h1 id="login-title">Sign in to the admin console.</h1>
          <p>
            Use Discord to prove owner or admin-role access before opening protected controls, Rust-backed receipts,
            and live-proof surfaces.
          </p>
        </div>

        {signedOut ? (
          <div className="login-notice is-success" role="status">
            <CheckCircle2Icon />
            <span>Signed out. The admin session was cleared on this device.</span>
          </div>
        ) : null}

        {denied ? (
          <div className="login-notice is-warning" role="alert">
            <LockKeyholeIcon />
            <span>Discord login did not complete. Try again when you are ready.</span>
          </div>
        ) : null}

        <div className="login-actions">
          <Button asChild size="lg">
            <Link
              href={loginHref}
              aria-label="Continue with Discord admin login"
              data-testid="discord-login-start"
            >
              <ShieldCheckIcon data-icon="inline-start" />
              Continue with Discord
              <ArrowRightIcon data-icon="inline-end" />
            </Link>
          </Button>
          <Button asChild variant="outline" size="lg">
            <Link href={returnTo} data-testid="discord-login-back">
              Back to console
            </Link>
          </Button>
        </div>

        <dl className="login-proof-list">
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
      </section>
    </main>
  );
}
