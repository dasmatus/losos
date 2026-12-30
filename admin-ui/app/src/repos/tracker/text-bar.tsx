import * as React from "react";
import { InputBar } from "@/components/input-bar/input-bar";
import type { MentionFieldHandle } from "@/components/mention-field";
import { useIssueFiles, withLine } from "./use-files";

export interface TextBarProps {
  project: string;
  value: string;
  onChange: React.Dispatch<React.SetStateAction<string>>;
  label: string;
  placeholder?: string;
  /** Ctrl+Enter. */
  onSubmit?: () => void;
  onCancel?: () => void;
  autoFocus?: boolean;
}

/** The input bar of LosOS Chat for an issue's description: taller, and
 *  saved with the buttons beside it, so Enter breaks a line. */
export function TextBar({ project, value, onChange, label, placeholder = "", onSubmit, onCancel, autoFocus }: TextBarProps) {
  const area = React.useRef<MentionFieldHandle>(null);
  const write = (markdown: string): void => onChange((current) => withLine(current, markdown));
  const files = useIssueFiles(project, write);
  return (
    <div
      data-text-bar
      onKeyDown={(event) => {
        if (event.key !== "Enter") return;
        // Enter in a picker's search box must not send the form around the bar.
        if (event.target instanceof HTMLInputElement) event.preventDefault();
        else if (onSubmit === undefined || !(event.metaKey || event.ctrlKey)) return;
        else {
          event.preventDefault();
          onSubmit();
        }
      }}
    >
      <InputBar
        area={area}
        value={value}
        onChange={onChange}
        placeholder={placeholder}
        label={label}
        onFile={files.onFile}
        help="git"
        onVoice={async (voice) => write(await files.send(voice))}
        onCancel={onCancel}
        autoFocus={autoFocus}
        className="border-t-0 px-0 pt-0 pb-0"
        fieldClassName="min-h-32 cursor-text"
      />
    </div>
  );
}
