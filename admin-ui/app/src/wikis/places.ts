/* Where LosOS Wiki's screen is: what each address under /wikis opens. */
import { pageAt, pageHref } from "@/wiki/links";

export type Open =
  | { kind: "none" }
  | { kind: "handbook" }
  | { kind: "kb"; slug: string }
  | { kind: "space"; owner: string; repo: string; page: string };

export function openAt(pathname: string, search: string): Open {
  const q = new URLSearchParams(search);
  if (q.has("handbook")) return { kind: "handbook" };
  const kb = q.get("kb");
  if (kb !== null && kb !== "") return { kind: "kb", slug: kb };
  const parts = pathname.replace(/^\/wikis\/?/u, "").split("/");
  const [owner, repo] = parts;
  if (owner === undefined || owner === "" || repo === undefined || repo === "") return { kind: "none" };
  return { kind: "space", owner: decodeURIComponent(owner), repo: decodeURIComponent(repo), page: pageAt(spaceBase(owner, repo), pathname) };
}

export const spaceBase = (owner: string, repo: string) => `/wikis/${encodeURIComponent(owner)}/${encodeURIComponent(repo)}`;

export function hrefOf(open: Open): string {
  switch (open.kind) {
    case "none":
      return "/wikis";
    case "handbook":
      return "/wikis?handbook";
    case "kb":
      return `/wikis?kb=${encodeURIComponent(open.slug)}`;
    case "space":
      return pageHref(spaceBase(open.owner, open.repo), open.page);
  }
}
