import * as React from "react";
import { toast } from "@/components/ui/toast";
import type { FleetOption } from "@/graph/manage/fleet-types";
import { isAbort, type OptionDoc, type OptionEditor } from "@/lib/api";
import { t } from "@/lib/i18n";
import { fits } from "@/lib/option-value";
import type { ApplyBarForm } from "@/screens/settings/apply-bar";

/* The settings an edge gateway keeps for its boxes, as a draft over what it
 * last answered. An Apply sends only what changed; the gateway then brings
 * each box in step by itself (edge/registrar/src/server/manage/fleet/). */

/** An option as the page draws it. */
export type FleetRow = Omit<FleetOption, "editor"> & OptionDoc;

/** A pending change: a literal, the default (null), or no longer decided. */
export type Pending = { raw: string | null } | "clear";

export interface FleetInput {
  set: Record<string, string | null>;
  clear: string[];
}

/** Where the settings come from: all boxes, or one. */
export interface FleetSource<T extends { options: FleetOption[] }> {
  load: (signal: AbortSignal) => Promise<T>;
  save: (input: FleetInput) => Promise<T>;
}

export interface FleetForm<T> extends ApplyBarForm {
  /** The last answer, or null before the first. */
  answer: T | null;
  rows: FleetRow[];
  failed: string | null;
  draft: Readonly<Record<string, Pending>>;
  change: (name: string, next: Pending) => void;
  /** Drop one pending change. */
  undo: (name: string) => void;
  problem: (row: FleetRow) => string | null;
}

enum Every {
  PollMs = 10_000,
}

function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/** `source` has to stay the same object between renders. */
export function useFleet<T extends { options: FleetOption[] }>(source: FleetSource<T>): FleetForm<T> {
  const [answer, setAnswer] = React.useState<T | null>(null);
  const [failed, setFailed] = React.useState<string | null>(null);
  const [draft, setDraft] = React.useState<Record<string, Pending>>({});
  const [applying, setApplying] = React.useState(false);

  React.useEffect(() => {
    const controller = new AbortController();
    const load = () =>
      source
        .load(controller.signal)
        .then((next) => {
          setAnswer(next);
          setFailed(null);
        })
        .catch((error: unknown) => {
          if (!isAbort(error)) setFailed(messageOf(error));
        });
    void load();
    const timer = window.setInterval(() => void load(), Every.PollMs);
    return () => {
      window.clearInterval(timer);
      controller.abort();
    };
  }, [source]);

  const rows = (answer?.options ?? []) as unknown as FleetRow[];
  const undo = (name: string) => setDraft(({ [name]: _dropped, ...rest }) => rest);
  const change = (name: string, next: Pending) => {
    const row = rows.find((one) => one.name === name);
    const same = next === "clear" ? row?.decided === false : row?.decided === true && row.set === next.raw;
    if (same) undo(name);
    else setDraft((now) => ({ ...now, [name]: next }));
  };
  const problem = (row: FleetRow): string | null => {
    const pending = draft[row.name];
    if (pending === undefined || pending === "clear" || pending.raw === null) return null;
    const misfit = fits(row.editor as OptionEditor, pending.raw);
    return misfit === null ? null : t(misfit.key, misfit.vars);
  };

  const apply = () => {
    const input: FleetInput = { set: {}, clear: [] };
    for (const [name, pending] of Object.entries(draft)) {
      if (pending === "clear") input.clear.push(name);
      else input.set[name] = pending.raw;
    }
    setApplying(true);
    source
      .save(input)
      .then((next) => {
        setAnswer(next);
        setDraft({});
        toast.done(t("fleet.saved"));
      })
      .catch((error: unknown) => toast.error(t("fleet.saveFailed"), messageOf(error), { help: "edge-manages-box" }))
      .finally(() => setApplying(false));
  };

  const count = Object.keys(draft).length;
  return {
    answer,
    rows,
    failed,
    draft,
    change,
    undo,
    problem,
    rebuild: null,
    dirty: count > 0,
    changeCount: count,
    valid: rows.every((row) => problem(row) === null),
    discard: () => setDraft({}),
    apply,
    applying,
  };
}
