import type { Mention } from "@/lib/mentions";

/* Where the links in LosOS Repos' Markdown lead. */

const otherDocuments = ["/api/", "/auth/", "/basic/", "/chat/", "/cloud/", "/repos/", "/handbook/", "/kb/", "/manage/", "/wiki/"];

export function mentionFromHref(href: string, label: string): Mention {
  if (href.startsWith("/repos/issues/")) {
    const key = href.slice("/repos/issues/".length).split(/[/?#]/)[0] ?? label;
    return { kind: "issue", id: `md:${href}`, label, detail: key, href, key };
  }
  if (href.startsWith("/mail")) return { kind: "mail", id: `md:${href}`, label, detail: "", href };
  if (href.startsWith("/chat")) return { kind: "chat", id: `md:${href}`, label, detail: "", href };
  if (href.startsWith("/repos/")) return { kind: "git", id: `md:${href}`, label, detail: "", href };
  return { kind: "file", id: `md:${href}`, label, detail: "", href, dir: false };
}

export function inApp(href: string): boolean {
  return href.startsWith("/") && !href.startsWith("//") && !otherDocuments.some((p) => href === p.slice(0, -1) || href.startsWith(p));
}

// /wikis is an admin-UI root route, not a Git page: keep it unprefixed.
export function isWikisRoute(path: string): boolean {
  return path === "/wikis" || path.startsWith("/wikis/");
}

export function safeHref(url: string): string | null {
  // The MDX crate maps javascript: targets to "#"; unwrap those instead of
  // keeping a dead link. Legitimate in-page anchors keep a fragment name.
  if (url === "#") return null;
  if (/^(https?:|mailto:)/iu.test(url)) return url;
  if (url.startsWith("/") && !url.startsWith("//")) return url;
  if (url.startsWith("#") && url.length > 1) return url;
  return null;
}
