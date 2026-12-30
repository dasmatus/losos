import { usePageRead, pageRead, type BoxRead } from "@/screens/settings/box-read";
import { listStoreMcps, listStoreServices, listStoreSkills, listStoreTemplates } from "./api";
import type { StoreItem, StoreList } from "./types";

/* One catalogue of the Store. The box answers at once with what it has read
 * so far and goes on reading in the background (`refreshing`), so this asks
 * again until everything is in; a source that did not load is named in
 * `unread` and everything else is shown without waiting for it. */

enum Again {
  AfterMs = 1_500,
}

interface Read {
  answer: StoreList | null;
  failed: boolean;
}

/** One catalogue, and how to have the box read its failed sources again. */
export interface CatalogueRead extends BoxRead<Read> {
  anew: () => Promise<StoreList>;
}

function catalogue(name: string, list: (options: { again?: boolean }) => Promise<StoreList>): CatalogueRead {
  const ask = async (again: boolean): Promise<StoreList> => {
    const answer = await list({ again });
    if (!Array.isArray(answer.items)) throw new Error("no list");
    return answer;
  };
  const read = pageRead<Read>(`store ${name}`, {
    ask: async () => ({ answer: await ask(false), failed: false }),
    refused: (_error, last) => ({ answer: last?.answer ?? null, failed: true }),
    next: ({ answer, failed }) => (answer?.refreshing === true && !failed ? Again.AfterMs : null),
  });
  return { ...read, anew: () => ask(true) };
}

export const mcpsRead = catalogue("mcps", listStoreMcps);
export const servicesRead = catalogue("services", listStoreServices);
export const templatesRead = catalogue("templates", listStoreTemplates);
export const skillsRead = (sources: string) => catalogue(`skills ${sources}`, (options) => listStoreSkills({ ...options, sources }));

export interface Catalogue {
  /** Null until there is something to show, or nothing left to wait for. */
  items: readonly StoreItem[] | null;
  answer: StoreList | null;
  /** The box did not answer at all. */
  failed: boolean;
  /** The sources that did not load. */
  unread: readonly string[];
  refreshing: boolean;
  /** Reads the sources that failed once more. */
  retry: () => void;
}

export function useCatalogue(read: CatalogueRead): Catalogue {
  const { state: { answer, failed }, put } = usePageRead(read);
  const refreshing = answer?.refreshing === true;
  const waiting = answer === null || (refreshing && answer.items.length === 0);
  const { anew } = read;
  return {
    items: waiting ? null : answer.items,
    answer,
    failed,
    unread: answer?.unread ?? [],
    refreshing,
    retry: () =>
      void anew().then(
        (now) => put({ answer: now, failed: false }),
        () => put((last) => ({ ...last, failed: true })),
      ),
  };
}
