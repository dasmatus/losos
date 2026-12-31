import * as React from "react";
import { useLocation } from "react-router-dom";
import { Button } from "@/components/ui/button";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { cn } from "@/lib/utils";
import { Files } from "@keyline-icons/react";
import { HintsSwitch } from "../hints/switch";
import { useHints, type Hints } from "../hints/use-hints";
import type { FileDiff } from "./file";
import { FileCard } from "./file-card";
import { FileTree } from "./file-tree";
import type { Ends } from "./pictures";
import { threadAt, type ReviewHooks } from "./threads";
import { useDiffView, type DiffView } from "./view";

export { threads, type ReviewHooks, type Thread } from "./threads";

/* The changes of a pull request (or of a comparison), file by file, with the
 * files as a tree beside them. On a pull request each line the diff shows
 * takes a comment: on the new side for an added or unchanged line, on the
 * old side for a removed one, the same rule LosOS Repos checks
 * (`ShownLines` in backend/forge-core/src/pulls/shown_lines.rs). */
export function DiffFiles({ files, ends, review }: { files: readonly FileDiff[]; ends: Ends; review?: ReviewHooks }) {
  const { chosen, view, choose } = useDiffView();
  const hints = useHints(files, ends);
  // On a wide window the tree is always there; on a narrow one it folds.
  const [treeOpen, setTreeOpen] = React.useState(false);
  const wanted = threadAt(useLocation().hash, review?.threads ?? [])?.root.path;
  const prefix = React.useId();
  const idOf = (file: FileDiff) => `${prefix}${file.filename}`;
  const jump = (file: FileDiff) => {
    setTreeOpen(false);
    // Once the tree is folded away, or the file would move under it.
    window.requestAnimationFrame(() => {
      const card = document.getElementById(idOf(file));
      card?.scrollIntoView({ block: "start" });
      card?.focus({ preventScroll: true });
    });
  };
  return (
    <div className="flex flex-col gap-3" data-diff>
      <Toolbar files={files} chosen={chosen} choose={choose} treeOpen={treeOpen} setTreeOpen={setTreeOpen} hints={hints} />
      <div className="grid gap-4 lg:grid-cols-[15rem_minmax(0,1fr)]">
        {files.length > 0 && (
          <aside className={cn("self-start lg:sticky lg:top-4 lg:flex lg:max-h-[calc(100dvh-2rem)] lg:flex-col", !treeOpen && "max-lg:hidden")}>
            <FileTree files={files} jump={jump} />
          </aside>
        )}
        <div className="flex min-w-0 flex-col gap-3">
          {files.map((file) => (
            <FileCard key={file.filename} file={file} id={idOf(file)} view={view} ends={ends} review={review} wanted={wanted === file.filename} hints={hints.of.get(file.filename)} />
          ))}
        </div>
      </div>
    </div>
  );
}

type ToolbarProps = {
  files: readonly FileDiff[];
  chosen: DiffView;
  choose: (view: DiffView) => void;
  treeOpen: boolean;
  setTreeOpen: (open: boolean) => void;
  hints: Hints;
};

function Toolbar({ files, chosen, choose, treeOpen, setTreeOpen, hints }: ToolbarProps) {
  const t = useT();
  const adds = files.reduce((sum, file) => sum + file.additions, 0);
  const dels = files.reduce((sum, file) => sum + file.deletions, 0);
  return (
    <div className="flex min-h-9 flex-wrap items-center gap-3">
      <Button variant="secondary" size="sm" className="lg:hidden" aria-expanded={treeOpen} onClick={() => setTreeOpen(!treeOpen)} data-tree-toggle>
        <KeylineIcon icon={Files} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        {t("gitFiles.tree")}
      </Button>
      <p className="text-[13px] text-ink">
        {t("git.diff.summary", { count: files.length })}{" "}
        {adds + dels > 0 && (
          <>
            <span className="font-medium text-ok">+{adds}</span> <span className="font-medium text-crit">−{dels}</span>
          </>
        )}
      </p>
      <HintsSwitch hints={hints} />
      <ToggleGroup value={chosen} onValueChange={(value) => choose(value === "split" ? "split" : "unified")} aria-label={t("gitFiles.view")} className="ml-auto max-md:hidden" data-diff-choice>
        <ToggleGroupItem value="unified">{t("gitFiles.unified")}</ToggleGroupItem>
        <ToggleGroupItem value="split">{t("gitFiles.split")}</ToggleGroupItem>
      </ToggleGroup>
    </div>
  );
}
