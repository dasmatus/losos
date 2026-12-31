/* The two buttons of the files bar. New makes something in the open folder:
 * a document, a presentation, a workbook, a diagram, a template or a folder,
 * or a document from a template, listed from this folder and the top-level
 * Templates folder (/cloud/office/new?template=<id>, from-template.tsx).
 * Upload takes files, and a whole folder from the arrow beside it. */

import * as React from "react";
import { useNavigate } from "react-router-dom";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { useAppActions } from "@/palette/app-actions";
import { ChartColumn, ChevronDown, File as FileIcon, FilePlus, FileSpreadsheet, FolderArrowUp, FolderPlus, Plus, Upload, Workflow } from "@keyline-icons/react";
import { cloud, type Entry } from "./api";
import { useNewDiagram } from "./new-diagram";
import { shownName, type Kind } from "./office/paper/new";

function templatesIn(entries: readonly Entry[]): Entry[] {
  return entries.filter((e) => !e.dir && /\.tmpltx?$/i.test(e.name));
}

/** The templates of the open folder, then the Templates folder's, each once.
 *  `load` asks for the latter; the menu calls it as it opens. */
function useTemplates(here: readonly Entry[]): { templates: Entry[]; load: () => void } {
  const [shared, setShared] = React.useState<Entry[]>([]);
  const load = () => {
    // Asked only when the folder is there, so a box without one logs no 404.
    cloud
      .list("")
      .then((top) => (top.entries.some((e) => e.dir && e.name === "Templates") ? cloud.list("Templates") : { entries: [] }))
      .then(
        (listed) => setShared(templatesIn(listed.entries)),
        () => setShared([]),
      );
  };
  const seen = new Set<number>();
  const templates = [...templatesIn(here), ...shared].filter((e) => !seen.has(e.id) && seen.add(e.id));
  return { templates, load };
}

function MenuIcon({ icon }: { icon: typeof Plus }) {
  return <KeylineIcon icon={icon} size={16} strokeWidth={1.5} color="currentColor" className="text-muted" aria-hidden="true" />;
}

export function NewMenu({
  folder,
  here,
  onNew,
  onWorkbook,
  onFolder,
  disabled,
}: {
  folder: string;
  here: readonly Entry[];
  onNew: (kind: Kind) => void;
  onWorkbook: () => void;
  onFolder: () => void;
  disabled: boolean;
}) {
  const t = useT();
  const navigate = useNavigate();
  const { templates, load } = useTemplates(here);
  const diagram = useNewDiagram(folder);
  // The search offers the same list, and brings what was picked on another page.
  const made = [
    { id: "new-document", kind: "paper", title: t("office.md.newDoc"), icon: FilePlus, run: () => onNew("paper") },
    { id: "new-presentation", kind: "slides", title: t("office.md.newDeck"), icon: ChartColumn, run: () => onNew("slides") },
    { id: "new-workbook", kind: "workbook", title: t("sheets.new"), icon: FileSpreadsheet, run: onWorkbook },
    { id: "new-diagram", kind: "diagram", title: t("dg.file.new"), icon: Workflow, run: diagram.make },
    { id: "new-template", kind: "tmplt", title: t("office.md.newTemplate"), icon: FileIcon, run: () => onNew("tmplt") },
    { id: "new-folder", kind: "folder", title: t("cloud.folder.new"), icon: FolderPlus, run: onFolder },
  ];
  useAppActions(t("shell.nav.cloud"), made.map((one) => ({ ...one, hidden: disabled || diagram.making })));
  return (
    <DropdownMenu onOpenChange={(open) => open && load()}>
      <DropdownMenuTrigger render={<Button size="sm" disabled={disabled || diagram.making} data-new="menu" />}>
        <KeylineIcon icon={Plus} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        {t("cloud.new")}
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="max-h-(--available-height) max-w-80 overflow-y-auto">
        {made.map((one) => (
          <React.Fragment key={one.id}>
            {one.kind === "folder" && <DropdownMenuSeparator />}
            <DropdownMenuItem onClick={one.run} data-new={one.kind}>
              <MenuIcon icon={one.icon} />
              {one.title}
            </DropdownMenuItem>
          </React.Fragment>
        ))}
        {templates.length > 0 && (
          <>
            <DropdownMenuSeparator />
            <DropdownMenuLabel>{t("paper.pickTemplate")}</DropdownMenuLabel>
            {templates.map((e) => (
              <DropdownMenuItem key={e.id} onClick={() => navigate(`/cloud/office/new?template=${e.id}`)} data-template={e.path}>
                <span className="truncate">{shownName(e.name)}</span>
              </DropdownMenuItem>
            ))}
          </>
        )}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

export function UploadButton({ onFiles, onFolder }: { onFiles: () => void; onFolder: () => void }) {
  const t = useT();
  return (
    <div className="flex items-center">
      <Button size="sm" variant="secondary" className="rounded-r-none" onClick={onFiles}>
        <KeylineIcon icon={Upload} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        {t("cloud.upload.files")}
      </Button>
      <DropdownMenu>
        <DropdownMenuTrigger
          render={<Button size="sm" variant="secondary" className="-ml-px rounded-l-none px-2" aria-label={t("cloud.upload.more")} title={t("cloud.upload.more")} data-upload-more />}
        >
          <KeylineIcon icon={ChevronDown} size={14} aria-hidden="true" />
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end">
          <DropdownMenuItem onClick={onFolder}>
            <MenuIcon icon={FolderArrowUp} />
            {t("cloud.upload.folder")}
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
    </div>
  );
}
