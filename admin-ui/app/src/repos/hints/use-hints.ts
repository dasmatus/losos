import * as React from "react";
import type { Hint } from "@/language-servers/protocol";
import type { MessageKey } from "@/lib/i18n";
import type { FileDiff } from "../diff/file";
import type { Ends } from "../diff/pictures";
import { HintsFailure } from "./failure";
import { languageOfCode, type Language } from "./language";
import { RunningServers } from "./running";

/* The hints of the files of a diff, while the switch is on. Off until
 * somebody turns it on, and kept in this browser. */

enum Most {
  /** Times a server is started again before the rest goes without. */
  Stops = 2,
}

enum Kept {
  On = "losos-repos-diff-hints",
}

const servers = new RunningServers();

function keptOn(): boolean {
  try {
    return window.localStorage.getItem(Kept.On) === "on";
  } catch {
    return false;
  }
}

function keepOn(on: boolean): void {
  try {
    window.localStorage.setItem(Kept.On, on ? "on" : "off");
  } catch {
    /* the choice lasts as long as the page */
  }
}

/** The changed files each server is asked about, in the diff's order. */
export function filesByLanguage(files: readonly FileDiff[]): Map<Language, string[]> {
  const found = new Map<Language, string[]>();
  for (const { filename, status, patch } of files) {
    const language = status === "deleted" || patch === null ? null : languageOfCode(filename);
    if (language !== null) found.set(language, [...(found.get(language) ?? []), filename]);
  }
  return found;
}

export interface Hints {
  /** Whether any changed file is in a language with a server. */
  possible: boolean;
  on: boolean;
  turn: (on: boolean) => void;
  /** Whether a server is still at work. */
  busy: boolean;
  /** Why some files have none. */
  failure: MessageKey | null;
  of: ReadonlyMap<string, readonly Hint[]>;
}

interface Progress {
  busy: number;
  failure: MessageKey | null;
  of: ReadonlyMap<string, readonly Hint[]>;
}

const nothing = (): Progress => ({ busy: 0, failure: null, of: new Map() });

export function useHints(files: readonly FileDiff[], ends: Ends): Hints {
  const { owner, repo, head } = ends;
  const [on, setOn] = React.useState(keptOn);
  const [progress, setProgress] = React.useState(nothing);
  const wanted = React.useMemo(() => filesByLanguage(files), [files]);
  const possible = head !== null && wanted.size > 0;
  React.useEffect(() => {
    if (!on || head === null) return undefined;
    let watching = true;
    const change = (how: (before: Progress) => Progress) => {
      if (watching) setProgress(how);
    };
    const ask = async (language: Language, paths: readonly string[]) => {
      let stops = 0;
      for (const path of paths) {
        if (!watching) return;
        try {
          const hints = await servers.hints({ owner, repo, sha: head }, language, path);
          change((before) => ({ ...before, of: new Map(before.of).set(path, hints) }));
        } catch (error) {
          const failure = error instanceof HintsFailure ? error.key : "gitHints.stopped";
          change((before) => ({ ...before, failure }));
          // The server stopped over this one file; another reads the rest.
          stops += 1;
          if (failure !== "gitHints.stopped" || stops > Most.Stops) return;
        }
      }
    };
    setProgress({ ...nothing(), busy: wanted.size });
    for (const [language, paths] of wanted) {
      void ask(language, paths).then(() => change((before) => ({ ...before, busy: before.busy - 1 })));
    }
    return () => {
      watching = false;
      servers.end(false);
    };
  }, [on, owner, repo, head, wanted]);
  const turn = (next: boolean) => {
    keepOn(next);
    setOn(next);
    if (next) return;
    setProgress(nothing());
    window.setTimeout(() => servers.end(true));
  };
  return { possible, on, turn, busy: progress.busy > 0, failure: progress.failure, of: progress.of };
}
