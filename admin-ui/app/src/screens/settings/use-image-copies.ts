import * as React from "react";

import { toast } from "@/components/ui/toast";
import { ApiError, isAbort, isUnauthorized } from "@/lib/api";
import { t } from "@/lib/i18n";
import { deleteImageCopy, getImageCopy, postImageCopy, type CloudImage, type ImageCopy } from "@/lib/vm-images";

/* The box copies an image from LosOS Cloud to the edge by itself, one at a
 * time, so this page only starts the copy and watches it. A page opened
 * while one runs, or after it ended, picks it up from there. */

/** Where on the pane the copy was asked for, and so where it is drawn. */
export type CopyPlace = "start" | "images";

export interface ImageCopies {
  /** The running copy, if there is one. */
  copy: ImageCopy | null;
  place: CopyPlace;
  /** The last image that arrived while this page watched. */
  landed: { id: string; place: CopyPlace } | null;
  start: (image: CloudImage, place: CopyPlace) => Promise<boolean>;
  stop: () => Promise<void>;
}

function complain(error: unknown): void {
  if (isAbort(error) || isUnauthorized(error)) return;
  const said = error instanceof Error && error.message.length > 0 ? error.message : t("machines.actionFailed");
  toast.error(t("machines.cloud.failedTitle"), said, {
    help: error instanceof ApiError && error.status === 503 ? "edge-not-found" : "index",
  });
}

export function useImageCopies(enabled: boolean, refresh: () => void): ImageCopies {
  const [copy, setCopy] = React.useState<ImageCopy | null>(null);
  // The copy this page asked for; anybody else's is drawn with the images.
  const [mine, setMine] = React.useState<{ id: string; place: CopyPlace } | null>(null);
  const told = React.useRef<string | null>(null);
  const [landed, setLanded] = React.useState<ImageCopies["landed"]>(null);
  const [turn, setTurn] = React.useState(0);
  const state = copy?.state ?? null;
  const running = state !== null;

  /* The end of a copy, told once: a person who may only look cannot dismiss
   * it on the box, and would find it again. */
  const tell = React.useCallback(
    (ended: ImageCopy) => {
      setCopy(null);
      if (told.current === ended.id) return;
      told.current = ended.id;
      if (ended.state === "stored" && ended.upload_id !== null) {
        setLanded({ id: ended.upload_id, place: mine?.id === ended.id ? mine.place : "images" });
        toast.success(t("machines.images.storedTitle"), t("machines.images.storedBody", { name: ended.name }), { keep: true });
      } else {
        toast.error(t("machines.cloud.failedTitle"), ended.error ?? t("machines.cloud.brokeOff"), { help: "index" });
      }
      refresh();
    },
    [mine, refresh],
  );

  React.useEffect(() => {
    if (!enabled) return;
    const controller = new AbortController();
    const look = async () => {
      let again = running;
      try {
        const now = await getImageCopy({ signal: controller.signal });
        if (controller.signal.aborted) return;
        if (now === null) {
          // Another page may have told its end, or the box restarted.
          if (state === "copying") toast.status(t("machines.cloud.goneTitle"), t("machines.cloud.goneBody"));
          if (running) refresh();
          setCopy(null);
        } else if (now.state === "copying" || now.state === "stopping") {
          setCopy(now);
        } else {
          // First the box, so that the next page does not tell it again.
          await deleteImageCopy(now.id).catch(() => {});
          tell(now);
        }
      } catch (error) {
        // The box is busy or restarting: the next look asks again.
        again ||= !(error instanceof ApiError) || error.status === 0 || error.status >= 500;
      }
      if (!controller.signal.aborted && again) setTurn((n) => n + 1);
    };
    const timer = window.setTimeout(() => void look(), running ? 1000 : turn === 0 ? 0 : 3000);
    return () => {
      window.clearTimeout(timer);
      controller.abort();
    };
  }, [enabled, running, state, turn, tell, refresh]);

  return {
    copy,
    place: mine !== null && mine.id === copy?.id ? mine.place : "images",
    landed,
    start: async (image, from) => {
      try {
        const started = await postImageCopy(image);
        setLanded(null);
        if (started !== null) setMine({ id: started.id, place: from });
        setCopy(started);
        return true;
      } catch (error) {
        complain(error);
        // Somebody else's copy may be what stood in the way: show it.
        setTurn((n) => n + 1);
        return false;
      }
    },
    stop: async () => {
      if (copy === null) return;
      try {
        const left = await deleteImageCopy(copy.id);
        // It ended before the stop arrived: say how.
        if (left?.state === "stored" || left?.state === "failed") return tell(left);
        setCopy(left);
        if (left === null) refresh();
      } catch (error) {
        complain(error);
        setTurn((n) => n + 1);
      }
    },
  };
}
