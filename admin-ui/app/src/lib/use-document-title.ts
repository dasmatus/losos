import * as React from "react";

/** Name the window after what the page shows, and give the old name back
 *  when the page goes: a document's name must not stay on the file list. */
export function useDocumentTitle(title: string | null): void {
  React.useEffect(() => {
    if (title === null) return undefined;
    const before = document.title;
    document.title = title;
    return () => {
      document.title = before;
    };
  }, [title]);
}
