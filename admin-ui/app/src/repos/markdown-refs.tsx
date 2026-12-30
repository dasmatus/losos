import type * as React from "react";
import { Link } from "react-router-dom";
import { MentionChip } from "@/components/mention-chip";
import type { Ctx } from "./markdown-html";
import { gp } from "./paths";

/* What a text names: an issue by its tracker name (`LOS-12`), an issue or a
 * pull request by its number (`#12`, `owner/repo#12`), or a person. */

function pattern(): RegExp {
  return /\b([A-Z][A-Z0-9]{1,5})-(\d+)\b|(^|[^\w.@])@([A-Za-z0-9][A-Za-z0-9_.-]*[A-Za-z0-9]|[A-Za-z0-9])|(?<![\w/#&.-])([\w.-]+\/[\w.-]+)?#(\d+)\b/gu;
}

function PersonChip({ login }: { login: string }) {
  return (
    <MentionChip
      mention={{
        kind: "person",
        id: `person:${login}`,
        label: login,
        detail: `@${login}`,
        person: {
          name: login,
          displayName: login,
          pronouns: "",
          about: "",
          accent: "teal",
          accentChosen: false,
          picture: null,
          banner: null,
        },
      }}
      interactive={false}
    />
  );
}

/** Where a match leads on LosOS Repos, or null when it names nothing. */
function placeOf(m: RegExpMatchArray, ctx: Ctx): string | null {
  if (m[1] !== undefined) return ctx.issueKeys?.has(m[1]) === true ? `/issues/${m[1]}-${m[2]}` : null;
  if (m[6] === undefined || ctx.repo === null) return null;
  return `/${m[5] ?? ctx.repo}/issues/${m[6]}`;
}

/** `text` with a link or a chip for each thing it names. */
export function refs(text: string, key: string, ctx: Ctx): React.ReactNode[] {
  if (ctx.issueKeys === null && ctx.repo === null) return [text];
  const out: React.ReactNode[] = [];
  let last = 0;
  let n = 0;
  const put = (from: number, to: number, node: React.ReactNode) => {
    if (from > last) out.push(text.slice(last, from));
    out.push(node);
    last = to;
  };
  for (const m of text.matchAll(pattern())) {
    const k = `${key}-r${n++}`;
    if (m[4] !== undefined) {
      const at = m.index + (m[3]?.length ?? 0);
      if (ctx.issueKeys !== null) put(at, at + 1 + m[4].length, <PersonChip key={k} login={m[4]} />);
      continue;
    }
    const place = placeOf(m, ctx);
    if (place === null) continue;
    put(
      m.index,
      m.index + m[0].length,
      <Link key={k} to={gp(place)} className="font-medium text-accent hover:underline" data-issue-ref>
        {m[0]}
      </Link>,
    );
  }
  if (last < text.length) out.push(text.slice(last));
  return out;
}
