import * as React from "react";
import {
  ApiError,
  getDomains,
  isUnauthorized,
  postDomainAdd,
  postDomainRemove,
  postDomainWallet,
  type BoundWallet,
  type CustomDomain,
} from "@/lib/api";
import { toast } from "@/components/ui/toast";
import { t } from "@/lib/i18n";
import { failed, partRead, usePartRead } from "./box-read";

/* The owner's own domains, as the official edge sees them.
 *
 * The edge does the checking: it looks the owner's TXT and CNAME records up
 * itself, every half minute while a domain waits and hourly once it is live,
 * and routes the domain when both are right. So this hook only reads the
 * edge's answer, and re-reads it on the same half-minute cadence while
 * anything is still waiting, so a domain turns live on the screen without a
 * reload. A box with nothing waiting asks once.
 *
 * Not offered is a quiet 200 with `available: false` (no official edge, no
 * proxy configured, or an edge with no DNS zone), the same shape the market
 * uses and for the same reason: the shell latches a 404 as "not served". */

export const DOMAINS_RECHECK_MS = 30000;

export type DomainsState =
  | { kind: "unavailable"; reason?: "noOfficialEdge" | null }
  | { kind: "failed"; message: string }
  | {
      kind: "ready";
      eligible: boolean;
      target: string | null;
      addresses: string[];
      maxDomains: number;
      domains: CustomDomain[];
      box: string;
      zone: string;
      names: string[];
      wallet: BoundWallet | null;
    };

export interface DomainsData {
  /** Null while the edge has not answered. */
  state: DomainsState | null;
  busy: boolean;
  refresh: () => void;
  add: (domain: string) => Promise<boolean>;
  remove: (domain: string) => Promise<boolean>;
  /** Bind the wallet that signed to the box's names, or unbind with null. */
  bindWallet: (binding: { address: string; signature: string } | null) => Promise<boolean>;
}

function stateOf(reply: Awaited<ReturnType<typeof getDomains>>): DomainsState {
  if (!reply.available) return { kind: "unavailable", reason: reply.reason };
  return {
    kind: "ready",
    eligible: reply.eligible,
    target: reply.target,
    addresses: reply.addresses,
    maxDomains: reply.max_domains,
    // An edge that predates wallets sends none of these: no names, nothing
    // bound, and the pane leaves the section out.
    domains: reply.domains.map((d) => ({ ...d, wallet: d.wallet ?? null })),
    box: reply.box ?? "",
    zone: reply.zone ?? "",
    names: reply.names ?? [],
    wallet: reply.wallet ?? null,
  };
}

/* Whether to ask again: a domain waits to go live, the edge has yet to look
 * for a bound wallet's record at one (a bind clears what it saw), or a
 * wallet could not yet find one of the box's own names. */
function waiting(state: DomainsState): boolean {
  if (state.kind !== "ready") return false;
  const { domains, names, wallet } = state;
  const published = wallet?.published;
  return (
    domains.some((d) => d.status === "waiting" || (wallet !== null && d.wallet === null)) ||
    (published != null && names.some((name) => published[name] !== "found"))
  );
}

export const domainsRead = partRead<DomainsState>("domains", {
  ask: async () => stateOf(await getDomains()),
  refused: failed,
  next: (state) => (waiting(state) ? DOMAINS_RECHECK_MS : null),
});

export function useDomains(): DomainsData {
  const { state, refresh, put } = usePartRead(domainsRead);
  const [busy, setBusy] = React.useState(false);

  /* One change at a time; the reply is the whole view, so it replaces the
   * state directly rather than asking again. A refusal is a toast with the
   * edge's own sentence: "taken by another box", "needs a payout address". */
  const act = React.useCallback(
    async (fn: () => ReturnType<typeof getDomains>, done: () => void): Promise<boolean> => {
      setBusy(true);
      try {
        put(stateOf(await fn()));
        done();
        return true;
      } catch (error) {
        if (!isUnauthorized(error)) {
          const said = error instanceof ApiError || error instanceof Error ? error.message : "";
          toast.error(
            t("panes.network.domains.failedTitle"),
            said.length > 0 ? said : t("panes.network.domains.failed"),
            { help: "custom-domain" },
          );
        }
        return false;
      } finally {
        setBusy(false);
      }
    },
    [put],
  );

  return {
    state,
    busy,
    refresh,
    add: (domain) =>
      act(
        () => postDomainAdd(domain),
        () => toast.success(t("panes.network.domains.addedTitle"), t("panes.network.domains.addedBody")),
      ),
    remove: (domain) =>
      act(
        () => postDomainRemove(domain),
        () => toast.done(t("panes.network.domains.removedTitle", { domain })),
      ),
    bindWallet: (binding) =>
      act(
        () => postDomainWallet(binding),
        () =>
          binding === null
            ? toast.done(t("panes.network.wallet.unboundTitle"))
            : toast.success(t("panes.network.wallet.boundTitle"), t("panes.network.wallet.boundBody")),
      ),
  };
}
