/** Convert a wall clock in the selected IANA zone to an instant, independent of browser timezone. */
export function eventTime(date: string, time: string, timeZone: string): string | null {
  if (!date || !time || !timeZone.trim()) return null;
  const wallTime = Date.parse(`${date}T${time}:00Z`);
  if (!Number.isFinite(wallTime) || new Date(wallTime).toISOString().slice(0, 16) !== `${date}T${time}`) return null;

  let formatter: Intl.DateTimeFormat;
  try {
    formatter = new Intl.DateTimeFormat("en-US", {
      timeZone: timeZone.trim(), hourCycle: "h23",
      year: "numeric", month: "2-digit", day: "2-digit",
      hour: "2-digit", minute: "2-digit", second: "2-digit",
    });
  } catch {
    return null;
  }

  function asWallClock(instant: number) {
    const parts = Object.fromEntries(formatter.formatToParts(instant).map(({ type, value }) => [type, Number(value)]));
    return Date.UTC(parts.year, parts.month - 1, parts.day, parts.hour, parts.minute, parts.second);
  }

  // A clock change can make a local time ambiguous or nonexistent. Check both offsets
  // and require exactly one valid instant instead of silently moving the event.
  const day = 86_400_000;
  const matches = new Set<number>();
  for (const probe of [wallTime - day, wallTime + day]) {
    const offset = asWallClock(probe) - probe;
    const instant = wallTime - offset;
    if (asWallClock(instant) === wallTime) matches.add(instant);
  }
  return matches.size === 1 ? new Date([...matches][0]).toISOString() : null;
}
