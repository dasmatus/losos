/* A cloud document in LosOS Office, at /cloud/office/:file. Native
 * `.paper`/`.slides`/`.tmplt` and Markdown open in LosOS editors; legacy
 * formats are imported into native LosOS Office, never in an embedded
 * editor (Collabora has been removed). */

import * as React from "react";
import { useNavigate, useParams } from "react-router-dom";
import { Button } from "@/components/ui/button";
import { useT } from "@/lib/i18n-react";
import { explain } from "../dialogs";
import { useAnswer } from "../reading";
import { LegacyImport } from "./import";
import { MarkdownOffice } from "./markdown/editor";
import { office, paperEditor } from "./question";

const PaperOffice = React.lazy(() => paperEditor().then((m) => ({ default: m.PaperOffice })));
const FromTemplate = React.lazy(() => import("./paper/from-template").then((m) => ({ default: m.FromTemplate })));

export function OfficePage() {
  const { file = "" } = useParams();
  return file === "new" ? <FromTemplate /> : <Document key={file} file={file} />;
}

function Document({ file }: { file: string }) {
  const t = useT();
  const navigate = useNavigate();
  const { value: opened, error } = useAnswer(office(file));
  const close = React.useCallback(() => {
    if (window.history.state?.idx > 0) navigate(-1);
    else navigate("/cloud/files");
  }, [navigate]);

  if (opened === null) {
    return (
      <div className="flex h-full flex-col items-center justify-center gap-4 p-6 text-center">
        <p className="max-w-md text-sm text-muted">{explain(error)}</p>
        <Button variant="secondary" onClick={close}>
          {t("office.back")}
        </Button>
      </div>
    );
  }
  if (opened.kind === "legacy") {
    return <LegacyImport info={opened.info} onClose={close} onImported={(id) => navigate(`/cloud/office/${id}`)} />;
  }
  const Editor = opened.kind === "paper" ? PaperOffice : MarkdownOffice;
  return <Editor entry={opened.entry} meta={opened.meta} onClose={close} />;
}
