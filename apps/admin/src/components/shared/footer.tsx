import Link from "next/link";

export function Footer() {
  return (
    <footer className="admin-footer">
      <span>Created by TJX © 2026</span>
      <div>
        <Link href="/legal/privacy">Privacy</Link>
        <Link href="/legal/gdpr">GDPR</Link>
      </div>
    </footer>
  );
}

