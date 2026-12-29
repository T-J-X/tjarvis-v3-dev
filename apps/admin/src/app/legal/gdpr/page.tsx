import Link from "next/link";
import glass from "@/components/shell/navigation-glass.module.css";

export default function GdprPage() {
  return (
    <main className="legal-page">
      <Link href="/admin" className="legal-brand">TJARVIS V3</Link>
      <h1>GDPR</h1>
      <article>
        <header className="legal-summary" data-console-banner>
          <h2>Self-hosted control for Discord server owners.</h2>
          <div className={glass.seam} aria-hidden="true" />
        </header>
        <p>
          TJX provides TJARVIS as a self-hosted Discord server tool. The server owner
          controls which guild features are enabled and which Discord channels, roles,
          messages, and automation rules are processed.
        </p>
        <p>
          People may request access, correction, deletion, restriction, or export of
          operational data from the server owner. Requests should identify the Discord
          account and server involved so the owner can locate the relevant records.
        </p>
        <p>
          Optional translation or infrastructure services are used only when configured
          by the owner. TJARVIS does not add advertising, profiling, analytics, or
          tracking processors.
        </p>
      </article>
      <footer>Created by TJX © 2026</footer>
    </main>
  );
}
