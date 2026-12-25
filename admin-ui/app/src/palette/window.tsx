import * as React from "react";
import { Dialog } from "@/components/ui/dialog";
import { useT } from "@/lib/i18n-react";
import { closePalette, paletteState, subscribePalette } from "./store";

/* The palette's popup, over whatever page it was opened on. `children`
 * draws the search inside it, given what the input opens with. */
export function PaletteWindow({ children }: { children: (initial: string) => React.ReactNode }) {
  const t = useT();
  const { open, query, serial } = React.useSyncExternalStore(subscribePalette, paletteState, paletteState);
  const titleId = React.useId();
  // The body stays until the dialog's way out (styles/dialog.css) has
  // finished: unmounted at once, an empty box would fade. With reduced
  // motion there is nothing to wait for and it goes at once.
  const [kept, setKept] = React.useState(open);
  React.useEffect(() => {
    if (open) {
      setKept(true);
      return;
    }
    let live = true;
    const leaving = document.getElementById(titleId)?.closest("dialog")?.getAnimations() ?? [];
    void Promise.allSettled(leaving.map((animation) => animation.finished)).then(() => {
      if (live) setKept(false);
    });
    return () => {
      live = false;
    };
  }, [open, titleId]);

  return (
    <Dialog
      open={open}
      onOpenChange={(next) => {
        if (!next) closePalette();
      }}
      labelledBy={titleId}
      data-slot="palette"
      dialogClassName="mt-[10vh] mb-auto w-[min(40rem,calc(100vw-2rem))] max-w-[min(40rem,calc(100vw-2rem))]"
      className="flex max-h-[min(34rem,calc(100dvh-14vh))] flex-col overflow-hidden"
    >
      <h2 id={titleId} className="sr-only">
        {t("palette.title")}
      </h2>
      {/* A fresh body per opening: the query starts from what was handed
          over and nothing lingers from the last search. */}
      {(open || kept) && <React.Fragment key={serial}>{children(query)}</React.Fragment>}
    </Dialog>
  );
}
