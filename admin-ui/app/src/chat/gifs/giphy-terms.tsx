/* GIPHY's attribution and terms, at the foot of the GIPHY tab. The
 * "Powered by GIPHY" mark is GIPHY's own picture (src/assets/giphy/, from
 * GIPHY's attribution kit) and stays in sight, as GIPHY's API terms ask.
 * The terms are behind the mark beside it: its salmon tooltip says what
 * goes to GIPHY, and a click opens a menu of GIPHY's three documents. */

import { CircleQuestion } from "@keyline-icons/react";
import poweredBy from "@/assets/giphy/powered-by.png";
import { Hint } from "@/components/hint";
import { Button } from "@/components/ui/button";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";

/** GIPHY's documents, as GIPHY links them. */
export enum GiphyTermsLink {
  User = "https://giphy.com/terms",
  Api = "https://support.giphy.com/hc/en-us/articles/360028134111-GIPHY-API-Terms-of-Service",
  Privacy = "https://giphy.com/privacy",
}

export function GiphyTerms() {
  const t = useT();
  const documents = [
    { href: GiphyTermsLink.User, name: t("gifs.terms.user") },
    { href: GiphyTermsLink.Api, name: t("gifs.terms.api") },
    { href: GiphyTermsLink.Privacy, name: t("gifs.terms.privacy") },
  ];
  return (
    <div data-slot="giphy-attribution" className="flex h-10 items-center justify-between gap-2 border-t border-line px-2">
      <img src={poweredBy} alt={t("gifs.poweredBy")} width={94} height={20} className="h-5 w-auto rounded-[3px]" />
      <DropdownMenu>
        <Hint forward text={t("gifs.terms.hint")}>
          <DropdownMenuTrigger
            aria-label={t("gifs.terms")}
            data-slot="giphy-terms"
            render={
              <Button variant="ghost" size="icon-sm" className="text-accent">
                <KeylineIcon icon={CircleQuestion} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
              </Button>
            }
          />
        </Hint>
        <DropdownMenuContent side="top" align="end">
          {documents.map((document) => (
            <DropdownMenuItem key={document.href} render={<a href={document.href} target="_blank" rel="noreferrer noopener" />}>
              {document.name}
            </DropdownMenuItem>
          ))}
        </DropdownMenuContent>
      </DropdownMenu>
    </div>
  );
}
