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
  const [place, setPlace] = React.useState<CopyPlace>("images");
  const [landed, setLanded] = React.useState<ImageCopies["landed"]>(null);
  const [turn, setTurn] = React.useState(0);
  const stopping = React.useRef(false);
  const running = copy !== null;

  /* The end of a copy is told once and then dismissed on the box, so the
   * next page does not tell it again. */
  const settle = React.useCallback(
    async (ended: ImageCopy) => {
      // First the box: another look must not find the same end again.
      await deleteImageCopy().catch(() => {});
      setCopy(null);
      if (ended.state === "stored" && ended.upload_id !== null) {
        setLanded({ id: ended.upload_id, place });
        toast.success(t("machines.images.storedTitle"), t("machines.images.storedBody", { name: ended.name }), { keep: true });
      } else {
        toast.error(t("machines.cloud.failedTitle"), ended.error ?? t("machines.cloud.brokeOff"), { help: "index" });
      }
      refresh();
    },
    [place, refresh],
  );

  React.useEffect(() => {
    if (!enabled) return;
    const controller = new AbortController();
    const look = async () => {
      try {
        const now = await getImageCopy({ signal: controller.signal });
        if (controller.signal.aborted || stopping.current) return;
        if (now === null) {
          if (running) complain(new Error(t("machines.cloud.brokeOff")));
          setCopy(null);
        } else if (now.state === "copying") {
          setCopy(now);
        } else {
          await settle(now);
        }
      } catch {
        // The box is busy or restarting: the next look asks again.
      }
      if (!controller.signal.aborted && running) setTurn((n) => n + 1);
    };
    const timer = window.setTimeout(() => void look(), running ? 1000 : 0);
    return () => {
      window.clearTimeout(timer);
      controller.abort();
    };
  }, [enabled, running, turn, settle]);

  return {
    copy,
    place,
    landed,
    start: async (image, from) => {
      try {
        const started = await postImageCopy(image);
        setPlace(from);
        setCopy(started);
        return true;
      } catch (error) {
        complain(error);
        return false;
      }
    },
    stop: async () => {
      stopping.current = true;
      try {
        await deleteImageCopy();
        setCopy(null);
      } catch (error) {
        complain(error);
        setTurn((n) => n + 1);
      } finally {
        stopping.current = false;
      }
      refresh();
    },
  };
}
