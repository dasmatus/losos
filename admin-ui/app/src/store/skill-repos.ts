import * as React from "react";
import type { MessageKey } from "@/lib/i18n";

/* The skill repositories a person added, beside the ones the box reads for
 * everyone. They are this browser's own list; the box checks every one of
 * them again (`?sources=` on GET /api/store/skills). */

enum Kept {
  Key = "losos-store-skill-repos",
}

enum Limit {
  /** As many as the box reads in one go. */
  Repositories = 8,
}

/** What was typed, as `owner/repo[/folder][#branch]`, or what is wrong. */
export function readSource(raw: string): { source: string } | { error: MessageKey } {
  const [body = "", ref, ...more] = raw
    .trim()
    .replace(/^https:\/\/github\.com\//, "")
    .replace(/\.git$/, "")
    .split("#");
  if (body === "") return { error: "storeSkills.custom.error.empty" };
  if (more.length > 0 || (ref !== undefined && (ref.includes("..") || !/^[A-Za-z0-9][A-Za-z0-9._/-]*$/.test(ref)))) {
    return { error: "storeSkills.custom.error.ref" };
  }
  const [owner, repo, ...folder] = body.replace(/\/$/, "").split("/");
  if (owner === undefined || repo === undefined) return { error: "storeSkills.custom.error.format" };
  const name = /^[A-Za-z0-9](?:[A-Za-z0-9._-]*[A-Za-z0-9])?$/;
  if (!name.test(owner)) return { error: "storeSkills.custom.error.owner" };
  if (!name.test(repo)) return { error: "storeSkills.custom.error.repo" };
  if (folder.some((part) => part === "." || part === ".." || !/^[A-Za-z0-9._-]+$/.test(part))) {
    return { error: "storeSkills.custom.error.path" };
  }
  const path = [owner, repo, ...folder].join("/");
  return { source: ref === undefined ? path : `${path}#${ref}` };
}

/** The ones this browser holds. */
export function readSkillSources(): string[] {
  try {
    const kept: unknown = JSON.parse(localStorage.getItem(Kept.Key) ?? "[]");
    if (!Array.isArray(kept)) return [];
    return kept.filter((entry): entry is string => typeof entry === "string" && "source" in readSource(entry)).slice(0, Limit.Repositories);
  } catch {
    return [];
  }
}

export interface SkillRepos {
  sources: readonly string[];
  full: boolean;
  add: (source: string) => void;
  remove: (source: string) => void;
}

export function useSkillRepos(): SkillRepos {
  const [sources, setSources] = React.useState<readonly string[]>(readSkillSources);
  const keep = (next: readonly string[]): void => {
    setSources(next);
    try {
      localStorage.setItem(Kept.Key, JSON.stringify(next));
    } catch {
      /* A browser that keeps nothing still shows them until it is closed. */
    }
  };
  return {
    sources,
    full: sources.length >= Limit.Repositories,
    add: (source) => sources.includes(source) || keep([...sources, source]),
    remove: (source) => keep(sources.filter((entry) => entry !== source)),
  };
}
