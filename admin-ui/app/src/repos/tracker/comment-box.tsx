import * as React from "react";
import { InputBar } from "@/components/input-bar/input-bar";
import type { MentionFieldHandle } from "@/components/mention-field";
import { useT } from "@/lib/i18n-react";
import { failed } from "../parts";
import { tracker, type IssueDetail } from "./api";
import { useIssueFiles, withLine } from "./use-files";

/** The input bar of LosOS Chat at the foot of an issue. Enter comments; a
 *  file goes into the words being written, a recording is a comment. */
export function CommentBox({ issue, onSent }: { issue: IssueDetail; onSent: () => void }) {
  const t = useT();
  const [text, setText] = React.useState("");
  const area = React.useRef<MentionFieldHandle>(null);
  const files = useIssueFiles(issue.project.key, (markdown) => {
    setText((current) => withLine(current, markdown));
    area.current?.focus();
  });
  const comment = async (body: string): Promise<void> => {
    await tracker.comment(issue.key, body);
    onSent();
  };
  const send = async (body: string): Promise<void> => {
    setText("");
    area.current?.focus();
    try {
      await comment(body);
    } catch (error) {
      // The words come back, before whatever was typed since.
      setText((current) => (current === "" ? body : `${body}\n${current}`));
      failed(t("tracker.error.change"), error);
    }
  };
  return (
    <div data-composer>
      <InputBar
        area={area}
        value={text}
        onChange={setText}
        placeholder={t("tracker.comment.placeholder")}
        label={t("tracker.comment.label")}
        onSend={(body) => void send(body)}
        onFile={files.onFile}
        help="git"
        onVoice={async (voice) => comment(await files.send(voice))}
      />
    </div>
  );
}
