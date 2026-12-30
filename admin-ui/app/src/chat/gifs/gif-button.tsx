/* The composer's GIF button: a popover beside it, like the emoji
 * button's, with a tab for each source the box turned on (config.ts).
 * GIPHY's tab searches and sends; Tenor's opens Tenor's site for a link
 * to paste, since Tenor has no search for other apps any more. With
 * neither on there is no button at all. */

import * as React from "react";
import type { MatrixClient } from "matrix-js-sdk";
import { ArrowUpRight, ImagePlay } from "@keyline-icons/react";
import { Hint } from "@/components/hint";
import { Button, buttonVariants } from "@/components/ui/button";
import { Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover";
import { toast } from "@/components/ui/toast";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { SearchInput } from "@/components/ui/search-input";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { useChatGifs } from "./config";
import type { GiphyGif } from "./giphy";
import { GiphyTab } from "./giphy-tab";
import { sendGif } from "./send";
import { tenorSearch } from "./tenor";

function TenorTab() {
  const t = useT();
  const [words, setWords] = React.useState("");
  return (
    <div className="flex flex-col gap-2 p-2">
      <SearchInput value={words} aria-label={t("gifs.tenor.open")} placeholder={t("gifs.tenor.open")} onChange={(event) => setWords(event.currentTarget.value)} />
      <Hint forward text={t("gifs.tenor.hint")}>
        <a href={tenorSearch(words)} target="_blank" rel="noreferrer noopener" data-slot="tenor-open" className={buttonVariants({ variant: "secondary", size: "sm" })}>
          <KeylineIcon icon={ArrowUpRight} className="size-4" />
          {t("gifs.tenor.open")}
        </a>
      </Hint>
    </div>
  );
}

export interface GifButtonProps {
  client: MatrixClient;
  roomId: string;
  /** A thread or a reply the GIF belongs to, as the composer makes it. */
  relation: Record<string, unknown> | null;
  onSent: () => void;
  disabled?: boolean;
}

export function GifButton({ client, roomId, relation, onSent, disabled = false }: GifButtonProps) {
  const t = useT();
  const gifs = useChatGifs();
  const [open, setOpen] = React.useState(false);
  const [opening, setOpening] = React.useState(0);
  if (gifs.giphy === null && !gifs.tenor) return null;
  const giphy = gifs.giphy;
  return (
    <Popover
      open={open}
      onOpenChange={(next) => {
        if (next) setOpening((n) => n + 1);
        setOpen(next);
      }}
    >
      <PopoverTrigger
        disabled={disabled}
        aria-label={t("gifs.open")}
        title={t("gifs.open")}
        data-slot="gif-button"
        render={
          <Button variant="ghost" size="icon-sm">
            <KeylineIcon icon={ImagePlay} className="size-4" />
          </Button>
        }
      />
      <PopoverContent side="top" align="end" className="w-[21rem] p-0">
        <Tabs key={opening} defaultValue={giphy !== null ? "giphy" : "tenor"} className="gap-0">
          {giphy !== null && gifs.tenor && (
            <TabsList className="mx-2 mt-2">
              <TabsTrigger value="giphy">GIPHY</TabsTrigger>
              <TabsTrigger value="tenor">{t("gifs.tenor")}</TabsTrigger>
            </TabsList>
          )}
          {giphy !== null && (
            <TabsContent value="giphy">
              <GiphyTab
                settings={giphy}
                onPick={(gif: GiphyGif) => {
                  setOpen(false);
                  sendGif(client, roomId, gif, relation)
                    .then(onSent)
                    .catch((error: unknown) => toast.error(t("gifs.sendFailed"), String(error), { help: "chat" }));
                }}
              />
            </TabsContent>
          )}
          {gifs.tenor && (
            <TabsContent value="tenor">
              <TenorTab />
            </TabsContent>
          )}
        </Tabs>
      </PopoverContent>
    </Popover>
  );
}
