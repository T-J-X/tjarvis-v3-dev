export function SessionUnavailable() {
  return (
    <main className="flex min-h-dvh items-center justify-center bg-background px-4 text-foreground">
      <div className="max-w-md space-y-3 rounded-lg border border-border bg-card p-6" role="alert">
        <h1 className="text-lg font-semibold">Session check unavailable</h1>
        <p className="text-sm text-muted-foreground">
          The console couldn’t reach the Rust service. Refresh this page to try again.
        </p>
      </div>
    </main>
  );
}
