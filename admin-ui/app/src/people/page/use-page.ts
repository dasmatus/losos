import * as React from "react";
import { toast } from "@/components/ui/toast";
import { ApiError } from "@/lib/api";
import { readAhead as keepAhead, useKept } from "@/kept/use-kept";
import { useT } from "@/lib/i18n-react";
import { emptyPage, pagedProfile, savePage, type PagedProfile, type ProfilePage } from "./api";

export type PageState =
  | { kind: "nobody" }
  | { kind: "failed" }
  | { kind: "ready"; profile: PagedProfile; page: ProfilePage };

export interface PageData {
  state: PageState;
  busy: boolean;
  /** Saves a change to the reader's own page; false when the box refused. */
  change: (change: Partial<ProfilePage>) => Promise<boolean>;
}

const ready = (profile: PagedProfile): PageState => ({ kind: "ready", profile, page: profile.page ?? emptyPage });

async function readPage(name: string): Promise<PageState> {
  try {
    return ready(await pagedProfile(name));
  } catch (error) {
    return { kind: error instanceof ApiError && error.status === 404 ? "nobody" : "failed" };
  }
}

/** Ask for the page at `path` before it is opened. */
export function readAhead(path: string): void {
  const name = decodeURIComponent(/^\/people\/([^/?#]+)/u.exec(path)?.[1] ?? "");
  if (name !== "") keepAhead(`person ${name} page`, () => readPage(name));
}

/** One person's profile page, and saving to it when it is the reader's. */
export function usePage(name: string): PageData {
  const t = useT();
  const { value: state, put } = useKept(`person ${name} page`, () => readPage(name));
  const [busy, setBusy] = React.useState(false);

  const change = async (wanted: Partial<ProfilePage>): Promise<boolean> => {
    setBusy(true);
    try {
      put(ready(await savePage(wanted)));
      return true;
    } catch (error) {
      const said = error instanceof ApiError ? error.message : "";
      toast.error(said === "" ? t("profile.failed") : said, undefined, { help: "index" });
      return false;
    } finally {
      setBusy(false);
    }
  };

  return { state, busy, change };
}
