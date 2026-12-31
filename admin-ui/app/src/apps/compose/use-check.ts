import * as React from "react";
import type { ComposeVerdict } from "@/graph/box/apps-types";
import { checkCompose, type ComposeTarget, type ComposeText } from "./target";

enum Rest {
  /** How long the text rests before the box checks it, in milliseconds. */
  Ms = 500,
}

/** What the box says about `text`, asked once it rests. Null while the
 *  answer to this very text is not there. */
export function useCheck(target: ComposeTarget, text: ComposeText, release: string): ComposeVerdict | null {
  const { kind, id } = target;
  const [answer, setAnswer] = React.useState<{ of: string; verdict: ComposeVerdict } | null>(null);
  const asked = JSON.stringify([release, text]);
  const ready = text.compose.trim() !== "" && (kind === "service" || release !== "");
  React.useEffect(() => {
    if (!ready) return;
    // The text as it was asked about: a render alone starts nothing.
    const [name, sent] = JSON.parse(asked) as [string, ComposeText];
    let stopped = false;
    const timer = window.setTimeout(() => {
      checkCompose({ kind, id }, sent, name)
        .then((verdict) => {
          if (!stopped) setAnswer({ of: asked, verdict });
        })
        .catch(() => {
          // The next change asks again, and saving says what the box thinks.
        });
    }, Rest.Ms);
    return () => {
      stopped = true;
      window.clearTimeout(timer);
    };
  }, [asked, ready, kind, id]);
  return answer?.of === asked ? answer.verdict : null;
}
