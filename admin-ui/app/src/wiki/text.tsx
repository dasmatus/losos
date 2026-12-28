import * as React from "react";
import { autocompletion } from "@codemirror/autocomplete";
import { markdown } from "@codemirror/lang-markdown";
import { Prec } from "@codemirror/state";
import { EditorView, placeholder } from "@codemirror/view";
import { CodeEditor } from "@/components/code-editor";
import { linkWords, type Known, type Spot } from "@/lib/code-help/links";
import { useT } from "@/lib/i18n-react";
import { git } from "@/repos/api";

/* The text of a wiki page while it is written. Its links offer the pages of
 * the space, and its tags those used in it. */

/** Written as prose: no numbers beside the lines, which wrap. */
const look = Prec.highest(
  EditorView.theme({
    ".cm-gutters": { display: "none" },
    ".cm-line": { padding: "0 12px" },
    ".cm-activeLine": { backgroundColor: "transparent" },
    ".cm-placeholder": { color: "var(--faint)" },
  }),
);

/** Pieces of the space's pages with a tag that starts like this one. */
async function tagged(owner: string, repo: string, tag: string): Promise<Known> {
  if (tag === "") return {};
  try {
    const hits = await git.wikiSearch(owner, repo, `#${tag}`);
    return { texts: hits.map((hit) => hit.text ?? "") };
  } catch {
    // The tags of the page itself are still offered.
    return {};
  }
}

export function WikiText({
  owner,
  repo,
  folder,
  names,
  value,
  onChange,
}: {
  owner: string;
  repo: string;
  folder: string;
  names: readonly string[];
  value: string;
  onChange: (text: string) => void;
}) {
  const t = useT();
  const pages = React.useRef(names);
  pages.current = names;
  const hint = t("wiki.edit.placeholder");
  const language = React.useMemo(() => {
    const known = (spot: Spot): Known | Promise<Known> =>
      spot.tag === undefined
        ? { pages: pages.current.map((path) => ({ path, aliases: [] })) }
        : tagged(owner, repo, spot.tag);
    return [
      markdown(),
      autocompletion({ override: [linkWords({ folder, known })] }),
      EditorView.lineWrapping,
      placeholder(hint),
      look,
    ];
  }, [owner, repo, folder, hint]);
  return <CodeEditor value={value} onChange={onChange} language={language} label={t("wiki.edit.text")} className="h-[32dvh] min-h-72" />;
}
