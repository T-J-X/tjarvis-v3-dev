import Link from "next/link";
import glass from "@/components/shell/navigation-glass.module.css";

export default function PrivacyPage() {
  return (
    <main className="legal-page">
      <Link href="/admin" className="legal-brand">TJARVIS V3</Link>
      <h1>Privacy policy</h1>
      <article>
        <header className="legal-summary" data-console-banner>
          <h2>Owner-controlled Discord operations data.</h2>
          <div className={glass.seam} aria-hidden="true" />
        </header>
        <p>
          TJARVIS stores the operational records needed for enabled server features:
          guild ids, channel ids, role ids, settings, audit events, jobs, webhook
          records, and delivery metadata.
        </p>
        <p>
          TJARVIS does not use advertising trackers, resale datasets, marketing
          pixels, or cross-site profiling. The server owner controls enabled modules,
          retention, backups, and Discord access.
        </p>
        <p>
          Message content is processed only when a server owner enables a feature that
          needs it, such as translation, moderation tests, welcome messages, event
          posts, or command previews.
        </p>
      </article>
      <footer>Created by TJX © 2026</footer>
    </main>
  );
}
