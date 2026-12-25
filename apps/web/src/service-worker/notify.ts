// A push, as the notification the phone shows (mobile-experience O1). Pure, so it is tested
// without a browser (`notify.test.ts`). The hub's name and icon come from its manifest, so a
// hub with a site of its own shows its own name, never another's.

/** The hub as its installed app's manifest names it. */
export interface Site {
  name: string;
  icon: string | undefined;
}

/** What the hub sends in a push (`notify::push`); every field may be missing. */
export interface Push {
  title?: unknown;
  body?: unknown;
  url?: unknown;
  tag?: unknown;
}

/** Where a notification without a page of its own opens. */
export const APPROVALS = "/approvals";

const text = (value: unknown): string | undefined => (typeof value === "string" && value !== "" ? value : undefined);

/** The hub's name and first icon from its manifest's JSON, or what is missing left empty. */
export function site(manifest: unknown): Site {
  const fields = (manifest ?? {}) as { name?: unknown; short_name?: unknown; icons?: unknown };
  const icons = Array.isArray(fields.icons) ? (fields.icons as Array<{ src?: unknown }>) : [];
  return { name: text(fields.name) ?? text(fields.short_name) ?? "", icon: text(icons[0]?.src) };
}

/** A push's payload, or nothing when it is not JSON. */
export function payload(read: () => unknown): Push {
  try {
    const value = read();
    return value !== null && typeof value === "object" ? (value as Push) : {};
  } catch {
    return {};
  }
}

/** The notification for `push` on the hub `site`. */
export function notification(push: Push, hub: Site): { title: string; options: NotificationOptions & { renotify: boolean } } {
  return {
    title: text(push.title) ?? hub.name,
    options: {
      body: text(push.body) ?? "Something is waiting for your approval.",
      data: { url: text(push.url) ?? APPROVALS },
      tag: text(push.tag) ?? "approval",
      renotify: true,
      requireInteraction: true,
      icon: hub.icon,
    },
  };
}

/** The address a tapped notification opens: its own page on this hub, never another site. */
export function opens(data: unknown, origin: string): string {
  const url = text((data as { url?: unknown } | null)?.url) ?? APPROVALS;
  let target: URL;
  try {
    target = new URL(url, origin);
  } catch {
    return new URL(APPROVALS, origin).href;
  }
  return target.origin === origin ? target.href : new URL(APPROVALS, origin).href;
}
