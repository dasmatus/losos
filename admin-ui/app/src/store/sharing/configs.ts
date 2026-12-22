import type { TagView } from "@/lib/api";
import type { MessageKey } from "@/lib/i18n";

/* What there is to share: the assistants, skills and areas of this box's
 * Tag settings, each under the id a share request carries. */

export type ConfigKind = "assistant" | "skill" | "area";

export interface ConfigOption {
  id: string;
  kind: ConfigKind;
  name: string;
}

/** The kinds in the order the picker lists them. */
export function configKinds(): { kind: ConfigKind; label: MessageKey }[] {
  return [
    { kind: "assistant", label: "storeSharing.filter.assistant" },
    { kind: "skill", label: "storeSharing.filter.skill" },
    { kind: "area", label: "storeSharing.filter.area" },
  ];
}

export function configsFromTag(view: TagView): ConfigOption[] {
  const named = (display: string, slug: string): string => (display.trim() === "" ? slug : display);
  return [
    ...view.assistants.map(({ slug, display }) => ({
      id: `tag-assistant:${slug}`,
      kind: "assistant" as const,
      name: named(display, slug),
    })),
    ...view.skills.map(({ slug, display }) => ({ id: `tag-skill:${slug}`, kind: "skill" as const, name: named(display, slug) })),
    ...view.areas.map((area) => ({
      id: `tag-area:${area.kind}:${area.ref}`,
      kind: "area" as const,
      name: `${area.kind} · ${area.ref}`,
    })),
  ];
}

/** https, ssh or the git@host:path form, so a typo is not sent at all. */
export function isGitAddress(text: string): boolean {
  return /^(https?:\/\/|ssh:\/\/|git:\/\/|git@)\S+$/i.test(text);
}

/** How long a signed link lives. */
export type Expiry = "day" | "week" | "month" | "never";

export function expiries(): Expiry[] {
  return ["day", "week", "month", "never"];
}

/** The date a choice stands for; null never expires. */
export function expiryAt(choice: Expiry): string | null {
  if (choice === "never") return null;
  const days = { day: 1, week: 7, month: 30 }[choice];
  return new Date(Date.now() + days * 86_400_000).toISOString();
}
