/* What this box can do beyond the steps every tour has, as the box itself
 * reports it, and who is looking, so the tour never shows a step for
 * something this person cannot open.
 *
 * Each feature is read from the answer its own code gives:
 *
 *   office   GET /api/options: losos.office.enable is on, or GET
 *            /office/api/files answers JSON (lib/office-folder.ts: a box
 *            that edits a folder of documents, which anyone may ask).
 *   repos    GET /repos/api/v1/user answers in JSON, even with a refusal:
 *            LosOS Repos runs here.
 *   lend     GET /api/options: the box declares losos.inference.lend.enable.
 *   byName   GET /api/domains: the edge gave this box names.
 *   chat     GET /api/me: `shared` lists chat.
 *   builder  GET /api/options: losos.builder.enable is on (Build with AI).
 *   profile  GET /api/me carries `picture`: this lososd keeps profiles.
 *   people   the Users pane is open to them: this box signs people in
 *            itself (LosOS Login), and they are an administrator.
 *   signIn   this box signs people in itself, and Your account is theirs.
 *
 * GET /api/options is an administrator's, so for anyone else the option-
 * based features stay out, which is right: lending, names and Build with
 * AI are the administrators' panes. A step whose pane this person cannot
 * open (paneOpen) is left out too. Until an answer comes, and if it never
 * does, the feature counts as missing. */

import * as React from "react";
import { getDomains, getOptions, runsOwnSignIn, useMe, type Me } from "@/lib/api";
import { useOfficeFolder } from "@/lib/office-folder";
import { paneOpen, type SettingsPaneId } from "@/screens/settings/panes";

export type Feature = "office" | "repos" | "lend" | "byName" | "chat" | "builder" | "profile" | "people" | "signIn";

export type BoxFeatures = Readonly<Record<Feature, boolean>>;

/** Who the tour is for: whoever runs the box, or someone who uses it. */
export type Audience = "owner" | "member";

/** What the two option answers say, by name without the `losos.` prefix. */
export interface OptionFacts {
  /** Names the box declares. */
  declared: ReadonlySet<string>;
  /** Names that are `true` in the running generation. */
  on: ReadonlySet<string>;
}

/** What the box answered outside /api/me and /api/options. */
export interface Probes {
  hasNames: boolean;
  officeFolder: boolean;
  repos: boolean;
}

/** The fields of /api/me that only newer lososd builds send. */
interface MeExtras {
  shared?: unknown;
  picture?: unknown;
}

/** The features, from what the box said. Pure, for the tests. */
export function featuresFrom(
  me: Me | null,
  options: OptionFacts | null,
  probes: Probes,
  open: (pane: SettingsPaneId) => boolean,
  standalone: boolean,
): BoxFeatures {
  const extras = (me ?? {}) as MeExtras;
  const shared = Array.isArray(extras.shared) ? extras.shared : [];
  const person = me !== null && me.spareKey !== true;
  return {
    office: options?.on.has("office.enable") === true || probes.officeFolder,
    repos: probes.repos,
    lend: options?.declared.has("inference.lend.enable") === true && open("market"),
    byName: probes.hasNames && open("network"),
    chat: shared.includes("chat"),
    builder:
      options?.on.has("builder.enable") === true && options?.on.has("ai.disable") !== true && open("look"),
    profile: person && "picture" in extras && open("account"),
    people: standalone && open("users"),
    signIn: person && standalone && open("account"),
  };
}

/** The owner's tour for an administrator and the spare key, the member's for everyone else. */
export function audienceOf(me: Me | null): Audience {
  return me === null || me.admin || me.spareKey ? "owner" : "member";
}

/** Whether `url` answers in JSON, even a refusal: the app behind it runs here.
 *  With the app off, nginx answers with a page or nothing. */
async function answersJson(url: string, signal: AbortSignal): Promise<boolean> {
  const res = await fetch(url, { credentials: "same-origin", signal });
  return res.status < 500 && (res.headers.get("content-type") ?? "").includes("application/json");
}

/** For the tour: this box's features, re-read when the person signed in changes. */
export function useBoxFeatures(): BoxFeatures {
  const me = useMe();
  const officeFolder = useOfficeFolder();
  const [options, setOptions] = React.useState<OptionFacts | null>(null);
  const [hasNames, setHasNames] = React.useState(false);
  const [repos, setRepos] = React.useState(false);
  // The spare key and a box that has not said who is signed in run it.
  const admin = audienceOf(me) === "owner";

  React.useEffect(() => {
    const controller = new AbortController();
    if (admin) {
      getOptions({ signal: controller.signal })
        .then((answer) => {
          if (!answer.available) return;
          setOptions({
            declared: new Set(answer.options.map((option) => option.name)),
            on: new Set(answer.options.filter((option) => option.current === true).map((option) => option.name)),
          });
        })
        .catch(() => {
          // No answer: the option-based steps stay out.
        });
      getDomains({ signal: controller.signal })
        .then((answer) => {
          const names = answer.available ? (answer as { names?: unknown }).names : undefined;
          setHasNames(Array.isArray(names) && names.length > 0);
        })
        .catch(() => {
          // No edge in reach: no names to be paid at.
        });
    }
    answersJson("/repos/api/v1/user", controller.signal)
      .then(setRepos)
      .catch(() => {
        // LosOS Repos is off or not answering: no Repos step.
      });
    return () => controller.abort();
  }, [admin]);

  return React.useMemo(
    () => featuresFrom(me, options, { hasNames, officeFolder, repos }, paneOpen, runsOwnSignIn()),
    [me, options, hasNames, officeFolder, repos],
  );
}
