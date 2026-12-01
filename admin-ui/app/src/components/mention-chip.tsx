import { Link } from "react-router-dom";
import { HugeiconsIcon, type IconSvgElement } from "@hugeicons/react";
import {
  BubbleChatIcon,
  GitBranchIcon,
  Mail01Icon,
  TaskDone01Icon,
} from "@hugeicons/core-free-icons";
import { PersonAvatar } from "@/components/person";
import { fileTypeIcon } from "@/lib/file-icons";
import { usePeople, type Mention, type MentionKind } from "@/lib/mentions";
import { hrefParts, routeIn, useSiteBase } from "@/lib/site";
import { cn } from "@/lib/utils";

/* One @ tag as a chip: a face for a person, a file-type glyph for a
 * document, a mark for an issue. The stored text stays Markdown or a
 * Matrix ID; this is only how it is drawn, in a composer and after it
 * is posted. */

const KIND_ICON: Partial<Record<MentionKind, IconSvgElement>> = {
  issue: TaskDone01Icon,
  git: GitBranchIcon,
  mail: Mail01Icon,
  chat: BubbleChatIcon,
};

export function mentionIcon(m: Pick<Mention, "kind" | "label"> & { dir?: boolean }): IconSvgElement {
  if (m.kind === "file") return fileTypeIcon(m.label, m.dir === true);
  return KIND_ICON[m.kind] ?? fileTypeIcon(m.label);
}

export function MentionChip({
  mention,
  href,
  interactive = true,
  className,
}: {
  mention: Mention;
  /** Override the mention's own href (a Matrix ID has none). */
  href?: string;
  /** Posted comments and messages are links; a composer chip is not. */
  interactive?: boolean;
  className?: string;
}) {
  const people = usePeople();
  const base = useSiteBase();
  const person = mention.kind === "person" ? (people.get(mention.person.name) ?? mention.person) : undefined;
  const label =
    mention.kind === "person"
      ? (person?.displayName.trim() || mention.label)
      : mention.label.replace(/^@/, "");
  const to = href ?? (mention.kind === "person" ? undefined : mention.href);
  const glyph = mention.kind === "person" ? null : mentionIcon(mention);
  const inner = (
    <>
      {mention.kind === "person" && person !== undefined ? (
        <PersonAvatar person={{ ...person, displayName: label }} size="xs" className="size-4 text-[8px]" />
      ) : (
        <HugeiconsIcon icon={glyph!} size={13} strokeWidth={1.5} color="currentColor" aria-hidden="true" className="shrink-0" />
      )}
      <span className="min-w-0 truncate">{mention.kind === "issue" && mention.detail !== "" && mention.detail !== label ? `${mention.detail} ${label}` : label}</span>
    </>
  );
  const cls = cn(
    "inline-flex max-w-full items-center gap-1 rounded-control bg-accent-wash px-1.5 py-0.5 align-baseline text-[12.5px] leading-tight font-medium text-accent",
    className,
  );
  const props = {
    className: cls,
    "data-mention": true,
    "data-testid": "mention-chip",
    "data-kind": mention.kind,
    contentEditable: false as const,
    suppressContentEditableWarning: true,
  };
  if (!interactive || to === undefined || to === "") {
    return <span {...props}>{inner}</span>;
  }
  const { path, search, hash } = hrefParts(to);
  const route = routeIn(base, path);
  if (route !== null) {
    return (
      <Link {...props} to={{ pathname: route, search, hash }} onMouseDown={(event) => event.preventDefault()}>
        {inner}
      </Link>
    );
  }
  return (
    <a {...props} href={to} onMouseDown={(event) => event.preventDefault()}>
      {inner}
    </a>
  );
}
