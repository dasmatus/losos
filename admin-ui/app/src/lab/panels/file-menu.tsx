/* The File menu: a new diagram, opening one from this computer or LosOS
 * Cloud, saving it there, downloading it as .canvasx or .canvas, and a
 * picture of it as SVG or PNG. */

import * as React from "react";
import { Button } from "@/components/ui/button";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { ChevronDown, Cloud, CloudUpload, Download, FilePlus, FolderOpen, Image } from "@keyline-icons/react";
import { CloudDialog } from "../canvas/cloud-dialog";
import { useAppActions } from "@/palette/app-actions";
import { ops } from "../ops";
import { useDiagram } from "../store";

export function FileMenu() {
  const s = useDiagram();
  const t = useT();
  const picker = React.useRef<HTMLInputElement>(null);
  const [cloud, setCloud] = React.useState<"open" | "save" | null>(null);
  const { files: f, downloads: d } = ops();
  // The menu's items, in the search on every page. The bar's own buttons
  // are found there as they are.
  useAppActions(t("dg.title"), [
    { id: "new-diagram", title: t("dg.file.new"), icon: FilePlus, words: "new diagram create blank", run: () => f.startNew() },
    { id: "open-file", title: t("dg.file.open"), icon: FolderOpen, words: "open file computer canvas", run: () => picker.current?.click() },
    { id: "cloud-open", title: t("dg.file.cloudOpen"), icon: Cloud, words: "open cloud", hidden: !s.cloud, run: () => setCloud("open") },
    { id: "cloud-save", title: t("dg.file.cloudSave"), icon: CloudUpload, words: "save cloud", hidden: !s.cloudFile, run: () => void f.saveQuick() },
    { id: "cloud-save-as", title: t("dg.file.cloudSaveAs"), icon: CloudUpload, words: "save as copy cloud", hidden: !s.cloud, run: () => setCloud("save") },
    { id: "download", title: t("dg.file.download"), icon: Download, words: "download export canvas canvasx", run: () => void d.packed() },
    { id: "download-plain", title: t("dg.file.downloadPlain"), icon: Download, words: "download export canvas obsidian", run: () => void d.plain() },
    { id: "svg", title: t("dg.file.svg"), icon: Image, words: "export picture svg", run: () => void d.picture("svg") },
    { id: "png", title: t("dg.file.png"), icon: Image, words: "export picture png", run: () => void d.picture("png") },
  ]);
  return (
    <>
      <DropdownMenu>
        <DropdownMenuTrigger render={<Button variant="ghost" size="sm" className="gap-1 px-2 text-ink" data-testid="file-menu" />}>
          {t("dg.file.menu")}
          <KeylineIcon icon={ChevronDown} size={14} />
        </DropdownMenuTrigger>
        <DropdownMenuContent>
          <DropdownMenuItem onClick={() => f.startNew()} data-testid="file-new">
            {t("dg.file.new")}
          </DropdownMenuItem>
          <DropdownMenuItem onClick={() => picker.current?.click()}>{t("dg.file.open")}</DropdownMenuItem>
          {s.cloud && (
            <>
              <DropdownMenuSeparator />
              <DropdownMenuItem onClick={() => setCloud("open")} data-testid="cloud-open">
                {t("dg.file.cloudOpen")}
              </DropdownMenuItem>
              {s.cloudFile && <DropdownMenuItem onClick={() => void f.saveQuick()}>{t("dg.file.cloudSave")}</DropdownMenuItem>}
              <DropdownMenuItem onClick={() => setCloud("save")} data-testid="cloud-save">
                {t("dg.file.cloudSaveAs")}
              </DropdownMenuItem>
            </>
          )}
          <DropdownMenuSeparator />
          <DropdownMenuItem onClick={() => void d.packed()} data-testid="file-download">{t("dg.file.download")}</DropdownMenuItem>
          <DropdownMenuItem onClick={() => void d.plain()} data-testid="file-download-plain">{t("dg.file.downloadPlain")}</DropdownMenuItem>
          <DropdownMenuItem onClick={() => void d.picture("svg")} data-testid="file-svg">{t("dg.file.svg")}</DropdownMenuItem>
          <DropdownMenuItem onClick={() => void d.picture("png")} data-testid="file-png">{t("dg.file.png")}</DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
      <input
        ref={picker}
        type="file"
        accept=".canvasx,.canvas,application/json"
        hidden
        data-testid="open-file"
        onChange={(e) => {
          const file = e.target.files?.[0];
          e.target.value = "";
          if (file) void f.openLocal(file);
        }}
      />
      <CloudDialog mode={cloud} onClose={() => setCloud(null)} />
    </>
  );
}
