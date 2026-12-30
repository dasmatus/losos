import * as React from "react";
import { ask } from "../questions";
import { start } from "../use-read";

enum Rest {
  /** How long a pointer rests on an issue before it is read. */
  Ms = 60,
}

/** For a list of issues: the one a pointer rests on, or presses, is read
 *  before it is opened. Its element names it in `data-issue-key`. */
export function useIssueAhead(): Pick<React.DOMAttributes<HTMLElement>, "onPointerOver" | "onPointerLeave" | "onPointerDown"> {
  const resting = React.useRef<ReturnType<typeof setTimeout>>(undefined);
  const read = (event: React.PointerEvent) => {
    const key = event.target instanceof Element ? event.target.closest<HTMLElement>("[data-issue-key]")?.dataset.issueKey : undefined;
    return () => (key === undefined ? undefined : start(ask.issue(key), ask.markdown()));
  };
  const leave = () => clearTimeout(resting.current);
  React.useEffect(() => leave, []);
  return {
    onPointerOver: (event) => {
      leave();
      resting.current = setTimeout(read(event), Rest.Ms);
    },
    onPointerLeave: leave,
    onPointerDown: (event) => read(event)(),
  };
}
