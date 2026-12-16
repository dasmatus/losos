/* The File menu: a new diagram, opening one from this computer or LosOS
 * Cloud, saving it there, downloading it as .canvas, and a picture of it as
 * SVG or PNG. */

import * as React from "react";
import { Button } from "@/components/ui/button";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { ChevronDown } from "@keyline-icons/react";
import { CloudDialog } from "../canvas/cloud-dialog";
import { ops } from "../ops";
import { useDiagram } from "../store";

export function FileMenu() {
  const s = useDiagram();
  const t = useT();
  const picker = React.useRef<HTMLInputElement>(null);
  const [cloud, setCloud] = React.useState<"open" | "save" | null>(null);
  const f = ops().files;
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
          <DropdownMenuItem onClick={() => void f.download()} data-testid="file-download">{t("dg.file.download")}</DropdownMenuItem>
          <DropdownMenuItem onClick={() => void f.picture("svg")} data-testid="file-svg">{t("dg.file.svg")}</DropdownMenuItem>
          <DropdownMenuItem onClick={() => void f.picture("png")} data-testid="file-png">{t("dg.file.png")}</DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
      <input
        ref={picker}
        type="file"
        accept=".canvas,application/json"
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
