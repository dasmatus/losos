import * as React from "react";
import type { EditorFlaw } from "@/components/editor/flaw-mark";
import { askDraft, type Flaw } from "./language";

/** Where the mistake of a script stands: the same object until it moves,
 *  because the editor redraws its mark on a new one. */
export function useFlawMark(script: string, flaw: Flaw | null): EditorFlaw | null {
  const line = flaw?.line ?? null;
  const column = flaw?.column ?? 1;
  const says = flaw?.says ?? "";
  return React.useMemo(() => {
    const range = line === null ? null : askDraft<[number, number]>(script, (draft) => draft.mark(line, column));
    return range === null ? null : { from: range[0], to: range[1], says };
  }, [script, line, column, says]);
}
