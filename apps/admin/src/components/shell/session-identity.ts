import type { AdminSession } from "@/lib/admin-auth";

// Only the signed user ID distinguishes a developer login. The display name
// can be chosen freely by a Discord user and carries no access information.
export function sessionIdentity(session: AdminSession) {
  if (session.authenticated !== true || typeof session.user_id !== "string" || !session.user_id.trim()) {
    return null;
  }
  const developer = session.user_id.startsWith("dev:");
  const username = typeof session.username === "string" ? session.username.trim() : "";
  const name = username || (developer ? "Developer" : "Discord user");
  const words = name.split(/\s+/);
  const shortName = words.length > 1
    ? Array.from(words[0])[0] + Array.from(words[words.length - 1])[0]
    : name;
  return {
    name,
    initials: Array.from(shortName.toUpperCase()).slice(0, 2).join(""),
    role: session.is_owner === true ? "Owner" : "Administrator",
    label: developer ? "Developer session" : "Discord session",
    developer,
  };
}
