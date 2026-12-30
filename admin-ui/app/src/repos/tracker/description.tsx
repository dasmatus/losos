import * as React from "react";
import { Pen } from "@keyline-icons/react";
import { Button } from "@/components/ui/button";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { Markdown } from "../markdown";
import type { IssueDetail } from "./api";
import { TextBar } from "./text-bar";

/** An issue's description, and the box it is changed in. */
export function Description({ issue, write, keys, onSave }: { issue: IssueDetail; write: boolean; keys: ReadonlySet<string>; onSave: (body: string) => Promise<void> }) {
  const t = useT();
  const [editing, setEditing] = React.useState(false);
  const [text, setText] = React.useState(issue.body);
  const [busy, setBusy] = React.useState(false);
  const submit = async () => {
    setBusy(true);
    await onSave(text);
    setBusy(false);
    setEditing(false);
  };
  if (editing) {
    return (
      <div className="flex flex-col gap-2">
        <TextBar project={issue.project.key} value={text} onChange={setText} onSubmit={() => void submit()} onCancel={() => setEditing(false)} label={t("tracker.field.description")} autoFocus />
        <div className="flex justify-end gap-2">
          <Button variant="secondary" size="sm" onClick={() => setEditing(false)}>
            {t("git.cancel")}
          </Button>
          <Button size="sm" onClick={() => void submit()} disabled={busy}>
            {t("tracker.save")}
          </Button>
        </div>
      </div>
    );
  }
  return (
    <div className="group relative" data-description>
      {issue.body.trim() === "" ? (
        write ? (
          <Button variant="ghost" size="inline" className="text-[13.5px]" onClick={() => setEditing(true)}>
            {t("tracker.description.add")}
          </Button>
        ) : null
      ) : (
        <Markdown source={issue.body} issueKeys={keys} pictures={`tracker/issues/${issue.key}`} />
      )}
      {write && issue.body.trim() !== "" && (
        <Button
          variant="ghost"
          size="icon-xs"
          onClick={() => {
            setText(issue.body);
            setEditing(true);
          }}
          className="absolute -top-1 right-0 opacity-0 group-hover:opacity-100 focus-visible:opacity-100"
          aria-label={t("tracker.description.edit")}
          title={t("tracker.description.edit")}
        >
          <KeylineIcon icon={Pen} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        </Button>
      )}
    </div>
  );
}
