import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import ts from "typescript";

// Load the actual standalone utility even on Node versions without TS support.
const source = new URL("../src/components/studio/event-time.ts", import.meta.url);
const { outputText } = ts.transpileModule(await readFile(source, "utf8"), {
  compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 },
});
const { eventTime } = await import("data:text/javascript;base64," + Buffer.from(outputText).toString("base64"));

test("the selected event zone controls the instant across host time zones", (t) => {
  const original = process.env.TZ;
  t.after(() => {
    if (original === undefined) delete process.env.TZ;
    else process.env.TZ = original;
  });
  for (const host of ["America/Los_Angeles", "UTC", "Asia/Tokyo"]) {
    process.env.TZ = host;
    assert.equal(new Intl.DateTimeFormat().resolvedOptions().timeZone, host);
    assert.equal(eventTime("2026-07-15", "19:00", "Europe/London"), "2026-07-15T18:00:00.000Z", host);
    assert.equal(eventTime("2026-07-15", "19:00", "UTC"), "2026-07-15T19:00:00.000Z", host);
    assert.equal(eventTime("2026-01-15", "19:00", "Europe/London"), "2026-01-15T19:00:00.000Z", host);
  }
});

test("London clock changes reject missing and repeated times but accept adjacent times", () => {
  for (const day of ["2026-03-29", "2026-10-25"]) {
    assert.equal(eventTime(day, "01:00", "Europe/London"), null, day);
    assert.equal(eventTime(day, "01:59", "Europe/London"), null, day);
  }
  assert.equal(eventTime("2026-03-29", "02:00", "Europe/London"), "2026-03-29T01:00:00.000Z");
  assert.equal(eventTime("2026-10-25", "02:00", "Europe/London"), "2026-10-25T02:00:00.000Z");
});

test("fractional offsets and date rollovers preserve the scheduled minute", () => {
  assert.equal(eventTime("2024-03-01", "00:15", "Asia/Kolkata"), "2024-02-29T18:45:00.000Z");
  assert.equal(eventTime("2026-01-01", "00:00", "Asia/Kathmandu"), "2025-12-31T18:15:00.000Z");
  assert.equal(eventTime("2026-07-15", "19:30", "America/Los_Angeles"), "2026-07-16T02:30:00.000Z");
  // Lord Howe Island moves its clock by 30 minutes.
  assert.equal(eventTime("2026-04-05", "01:45", "Australia/Lord_Howe"), null);
  assert.equal(eventTime("2026-10-04", "02:15", "Australia/Lord_Howe"), null);
});

test("invalid or incomplete input cannot silently roll over or use the host zone", () => {
  for (const date of ["", "2026-02-29", "2026-04-31", "2026-13-01"]) {
    assert.equal(eventTime(date, "12:00", "UTC"), null, date);
  }
  for (const time of ["", "24:00", "12:60", "12:30:00"]) {
    assert.equal(eventTime("2026-07-15", time, "UTC"), null, time);
  }
  for (const zone of ["", "   ", "Unlisted/Nowhere"]) {
    assert.equal(eventTime("2026-07-15", "12:00", zone), null, zone);
  }
});
