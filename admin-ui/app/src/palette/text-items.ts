import { Code, FileSearch } from "@keyline-icons/react";
import type { useT } from "@/lib/i18n-react";
import type { Item } from "./items";
import { remoteItems } from "./remote-rows";
import { cloudTextHref, gitTextHref, type CloudText, type GitText, type Remote } from "./sources";

/** A text match; one in LosOS Cloud says which file it is in. */
export interface TextItem extends Item {
  path?: string;
}

/** Text inside files: LosOS Cloud's first, then the repositories'. */
export function textItems(cloud: Remote<CloudText>, git: Remote<GitText>, query: string, t: ReturnType<typeof useT>): TextItem[] {
  const inCloud = (hit: CloudText): TextItem => {
    const cut = hit.path.lastIndexOf("/");
    return {
      id: `text-cloud-${hit.path}`,
      group: "text",
      title: hit.path.slice(cut + 1),
      location: cut < 0 ? t("palette.inCloud") : `${t("palette.inCloud")} · ${hit.path.slice(0, cut)}`,
      snippet: hit.snippet,
      words: hit.snippet.join(""),
      icon: FileSearch,
      target: { kind: "href", href: cloudTextHref(hit) },
      path: hit.path,
    };
  };
  const inGit = (hit: GitText): TextItem => ({
    id: `text-git-${hit.owner}-${hit.repo}-${hit.path}-${hit.line}`,
    group: "text",
    title: hit.path.slice(hit.path.lastIndexOf("/") + 1),
    location: `${hit.owner}/${hit.repo} · ${t("palette.text.line", { line: String(hit.line) })}`,
    snippet: hit.snippet,
    words: hit.snippet.join(""),
    icon: Code,
    target: { kind: "href", href: gitTextHref(hit) },
  });
  return [...remoteItems(cloud, query, inCloud), ...remoteItems(git, query, inGit)];
}
