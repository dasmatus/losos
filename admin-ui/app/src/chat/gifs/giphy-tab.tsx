/* The GIPHY half of the GIF picker: a search field, a grid of results
 * (what is trending while the field is empty) and GIPHY's attribution,
 * which its terms want on screen wherever its search is. The terms
 * themselves sit behind the salmon tooltip of the mark beside it.
 * A new key is limited to 100 searches an hour for the whole box, so the
 * search waits for a pause in typing rather than running on every key. */

import * as React from "react";
import { Button } from "@/components/ui/button";
import { Spinner } from "@/components/ui/spinner";
import { SearchInput } from "@/components/ui/search-input";
import { useLocale, useT } from "@/lib/i18n-react";
import type { GiphySettings } from "./config";
import { type GiphyGif, searchGiphy } from "./giphy";
import { GiphyTerms } from "./giphy-terms";

type Results = { gifs: GiphyGif[]; state: "loading" | "ready" | "failed" };

/** What is asked: the words, and how many results are shown already. */
type Ask = { query: string; offset: number };

function useGiphy(settings: GiphySettings, { query, offset }: Ask): Results {
  const lang = useLocale();
  const [results, setResults] = React.useState<Results>({ gifs: [], state: "loading" });
  React.useEffect(() => {
    const stop = new AbortController();
    const wait = window.setTimeout(
      () => {
        setResults((was) => ({ gifs: offset === 0 ? [] : was.gifs, state: "loading" }));
        searchGiphy(settings, query, offset, lang, stop.signal)
          .then((found) => setResults((was) => ({ gifs: offset === 0 ? found : [...was.gifs, ...found], state: "ready" })))
          .catch(() => {
            if (!stop.signal.aborted) setResults((was) => ({ gifs: was.gifs, state: "failed" }));
          });
      },
      query.trim() === "" || offset > 0 ? 0 : 600,
    );
    return () => {
      window.clearTimeout(wait);
      stop.abort();
    };
  }, [settings, query, offset, lang]);
  return results;
}

export function GiphyTab({ settings, onPick }: { settings: GiphySettings; onPick: (gif: GiphyGif) => void }) {
  const t = useT();
  const [ask, setAsk] = React.useState<Ask>({ query: "", offset: 0 });
  const { gifs, state } = useGiphy(settings, ask);
  const query = ask.query;
  return (
    <div className="flex flex-col">
      <div className="p-2">
        <SearchInput autoFocus value={query} aria-label={t("gifs.search")} placeholder={t("gifs.search")} onChange={(event) => setAsk({ query: event.currentTarget.value, offset: 0 })} />
      </div>
      <div data-slot="gif-grid" role="list" aria-label={t("gifs.picker")} className="grid h-72 auto-rows-min grid-cols-2 gap-1 overflow-y-auto px-2 pb-2">
        {gifs.map((gif) => (
          <button
            key={gif.id}
            type="button"
            role="listitem"
            title={gif.title}
            aria-label={gif.title === "" ? t("gifs.open") : gif.title}
            onClick={() => onPick(gif)}
            className="overflow-hidden rounded-control bg-sunk outline-none focus-visible:ring-2 focus-visible:ring-accent/40"
          >
            <img src={gif.preview} alt="" width={gif.width} height={gif.height} loading="lazy" crossOrigin="anonymous" referrerPolicy="no-referrer" className="h-auto w-full" />
          </button>
        ))}
        {state === "loading" && (
          <div className="col-span-2 grid h-16 place-items-center">
            <Spinner size={20} label={t("gifs.loading")} />
          </div>
        )}
        {state === "failed" && <p className="col-span-2 p-3 text-center text-[13px] text-ink">{t("gifs.failed")}</p>}
        {state === "ready" && gifs.length === 0 && <p className="col-span-2 p-3 text-center text-[13px] text-ink">{t("gifs.none", { query: query.trim() })}</p>}
        {state === "ready" && gifs.length > 0 && gifs.length % 24 === 0 && (
          <Button variant="ghost" size="sm" className="col-span-2" onClick={() => setAsk({ query, offset: gifs.length })}>
            {t("gifs.more")}
          </Button>
        )}
      </div>
      <GiphyTerms />
    </div>
  );
}
