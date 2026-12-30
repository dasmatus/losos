import * as React from "react";
import { RowButton } from "@/components/ui/row-button";
import { SearchInput } from "@/components/ui/search-input";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { ArrowDown, ArrowRight } from "@keyline-icons/react";
import type { FileDiff } from "./file";
import { statusLook } from "./status";
import { buildTree, type TreeEntry, type TreeFolder } from "./tree";

type Jump = (file: FileDiff) => void;

/* The changed files in their folders, with a field that finds one. A press
 * on a file goes to it in the diff. */
export function FileTree({ files, jump }: { files: readonly FileDiff[]; jump: Jump }) {
  const t = useT();
  const [filter, setFilter] = React.useState("");
  const top = React.useMemo(() => buildTree(files, filter), [files, filter]);
  return (
    <nav aria-label={t("gitFiles.tree")} className="flex min-h-0 flex-col gap-2" data-file-tree>
      <SearchInput value={filter} onChange={(e) => setFilter(e.target.value)} aria-label={t("gitFiles.filter")} placeholder={t("gitFiles.filter")} />
      {top.entries.length === 0 ? (
        <p className="px-2 text-[13px] text-ink">{t("gitFiles.noMatch")}</p>
      ) : (
        <div className="min-h-0 overflow-y-auto overscroll-contain">
          <Entries entries={top.entries} jump={jump} />
        </div>
      )}
    </nav>
  );
}

function Entries({ entries, jump }: { entries: readonly TreeEntry[]; jump: Jump }) {
  return (
    <ul className="flex flex-col">
      {entries.map((entry) =>
        "folder" in entry ? (
          <FolderRow key={`${entry.folder.path}/`} folder={entry.folder} jump={jump} />
        ) : (
          <FileRow key={entry.file.filename} file={entry.file} jump={jump} />
        ),
      )}
    </ul>
  );
}

function FolderRow({ folder, jump }: { folder: TreeFolder; jump: Jump }) {
  const [open, setOpen] = React.useState(true);
  return (
    <li>
      <RowButton className="gap-1.5 py-1 text-[12.5px]" aria-expanded={open} title={folder.path} onClick={() => setOpen(!open)}>
        <KeylineIcon icon={open ? ArrowDown : ArrowRight} size={12} strokeWidth={1.5} color="currentColor" className="shrink-0" aria-hidden="true" />
        <span className="truncate font-medium">{folder.name}</span>
      </RowButton>
      {open && (
        <div className="ml-[13px] border-l border-line pl-1">
          <Entries entries={folder.entries} jump={jump} />
        </div>
      )}
    </li>
  );
}

function FileRow({ file, jump }: { file: FileDiff; jump: Jump }) {
  const t = useT();
  const { icon, colour, label } = statusLook(file);
  return (
    <li>
      <RowButton className="gap-1.5 py-1 text-[12.5px]" title={file.filename} onClick={() => jump(file)} data-tree-file={file.filename} data-status={file.status}>
        <KeylineIcon icon={icon} size={14} strokeWidth={1.5} color="currentColor" className={`shrink-0 ${colour}`} aria-hidden="true" />
        <span className="truncate">{file.filename.slice(file.filename.lastIndexOf("/") + 1)}</span>
        <span className="sr-only">{t(label)}</span>
      </RowButton>
    </li>
  );
}
