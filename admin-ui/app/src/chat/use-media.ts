import * as React from "react";
import type { MatrixClient } from "matrix-js-sdk";
import { TooBig } from "./limited-body";
import { type FetchOptions, holdMedia, type MediaSource } from "./media";

/** What a file came to: its blob: URL, or null while it is on its way. */
export type Media = { url: string | null; failed: boolean; tooBig: boolean };

const waiting: Media = { url: null, failed: false, tooBig: false };

/** An event's media for as long as the component shows it; `source` null
 *  for nothing to fetch yet. */
export function useMedia(client: MatrixClient, source: MediaSource | null, mime: string, { thumb, atMost }: FetchOptions = {}): Media {
  const [media, setMedia] = React.useState<Media>(waiting);
  const key = source === null ? null : (source.file?.url ?? source.url ?? "");
  React.useEffect(() => {
    setMedia(waiting);
    if (source === null) return;
    let live = true;
    const held = holdMedia(client, source, mime, { thumb, atMost });
    held.url
      .then((url) => live && setMedia({ ...waiting, url }))
      .catch((error: unknown) => {
        const tooBig = error instanceof TooBig;
        if (live) setMedia({ url: null, failed: !tooBig, tooBig });
      });
    return () => {
      live = false;
      held.release();
    };
    // The source object is rebuilt each render; its URL is what matters.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [client, key, mime, thumb, atMost]);
  return media;
}
