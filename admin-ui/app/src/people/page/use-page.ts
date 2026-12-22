import * as React from "react";
import { toast } from "@/components/ui/toast";
import { ApiError, isAbort } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { emptyPage, pagedProfile, savePage, type PagedProfile, type ProfilePage } from "./api";

export type PageState =
  | { kind: "loading" }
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

/** One person's profile page, and saving to it when it is the reader's. */
export function usePage(name: string): PageData {
  const t = useT();
  const [state, setState] = React.useState<PageState>({ kind: "loading" });
  const [busy, setBusy] = React.useState(false);

  React.useEffect(() => {
    const controller = new AbortController();
    setState({ kind: "loading" });
    pagedProfile(name, { signal: controller.signal }).then(
      (profile) => {
        if (!controller.signal.aborted) setState(ready(profile));
      },
      (error: unknown) => {
        if (controller.signal.aborted || isAbort(error)) return;
        setState({ kind: error instanceof ApiError && error.status === 404 ? "nobody" : "failed" });
      },
    );
    return () => controller.abort();
  }, [name]);

  const change = async (wanted: Partial<ProfilePage>): Promise<boolean> => {
    setBusy(true);
    try {
      setState(ready(await savePage(wanted)));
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
