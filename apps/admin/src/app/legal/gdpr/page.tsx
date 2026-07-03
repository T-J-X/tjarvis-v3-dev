import Link from "next/link";

export default function GdprPage() {
  return (
    <main className="legal-page">
      <Link href="/admin" className="legal-brand">TJARVIS V3</Link>
      <article>
        <p className="context-label">GDPR</p>
        <h1>Self-hosted control for Discord server owners.</h1>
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
