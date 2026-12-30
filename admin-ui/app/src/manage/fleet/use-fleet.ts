import * as React from "react";
import { toast } from "@/components/ui/toast";
import type { FleetOption } from "@/graph/manage/fleet-types";
import type { OptionDoc, OptionEditor } from "@/lib/api";
import { t } from "@/lib/i18n";
import { fits } from "@/lib/option-value";
import type { ApplyBarForm } from "@/screens/settings/apply-bar";
import { failed, pageRead, usePageRead, type BoxRead, type Failed } from "@/screens/settings/box-read";
import { Pace } from "../reads";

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

type FleetState<T> = Failed | { kind: "ready"; answer: T };

/** What the gateway keeps under `key`; a failed reread keeps the last answer. */
export function fleetRead<T>(key: string, ask: () => Promise<T>): BoxRead<FleetState<T>> {
  return pageRead<FleetState<T>>(key, {
    ask: async () => ({ kind: "ready", answer: await ask() }),
    refused: (error, last) => (last?.kind === "ready" ? last : failed(error)),
    next: () => Pace.Boxes,
  });
}

/** Where the settings come from: all boxes, or one. */
export interface FleetSource<T extends { options: FleetOption[] }> {
  read: BoxRead<FleetState<T>>;
  save: (input: FleetInput) => Promise<T>;
}

export interface FleetForm<T> extends ApplyBarForm {
  /** The last answer, or null if the gateway gave none. */
  answer: T | null;
  rows: FleetRow[];
  failed: string | null;
  draft: Readonly<Record<string, Pending>>;
  change: (name: string, next: Pending) => void;
  /** Drop one pending change. */
  undo: (name: string) => void;
  problem: (row: FleetRow) => string | null;
}

function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

export function useFleet<T extends { options: FleetOption[] }>(source: FleetSource<T>): FleetForm<T> {
  const { state, put } = usePageRead(source.read);
  const answer = state.kind === "ready" ? state.answer : null;
  const [draft, setDraft] = React.useState<Record<string, Pending>>({});
  const [applying, setApplying] = React.useState(false);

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
        put({ kind: "ready", answer: next });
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
    failed: state.kind === "failed" ? state.message : null,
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
