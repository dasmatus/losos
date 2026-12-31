import type * as React from "react";

import { Rich, useT } from "@/lib/i18n-react";
import { Action, Actions, type Choice, NameField, Pick, Say } from "../kit";
import { Going } from "./Going";

/** The box's name, typed into the sentence. Boxes that answer meanwhile
 *  are in a list beside it. */
export function Type({
  address,
  onAddress,
  choices,
  looking,
  asking,
  onOpen,
  onLook,
}: {
  address: string;
  onAddress: (address: string) => void;
  choices: Choice[];
  looking: boolean;
  asking: string | null;
  onOpen: (url: string) => void;
  /** Null where nothing can look, as inside Telegram. */
  onLook: (() => void) | null;
}) {
  const t = useT();
  const start = (event: React.FormEvent) => {
    event.preventDefault();
    onOpen(asAddress(address));
  };
  const none = !looking && choices.length === 0;
  const more = onLook === null ? t("telegram.type") : none ? t("native.connect.none") : t("native.connect.detail");
  const field = (
    <NameField
      more={more}
      aria-label={t("native.connect.address")}
      placeholder="tidy-losos"
      value={address}
      onChange={(event) => onAddress(event.currentTarget.value)}
    />
  );
  return (
    <form aria-label={t("native.connect.title")} onSubmit={start}>
      <Say>
        <Rich k="native.connect.called" vars={{ name: field }} />
      </Say>
      <Actions>
        <Action primary type="submit" disabled={address.trim() === "" || asking !== null}>
          <Going on={asking !== null}>{t("native.connect.go")}</Going>
        </Action>
        {choices.length > 0 && (
          <Pick
            className="first-choose"
            label={t("native.connect.which")}
            choices={choices}
            disabled={asking !== null}
            onPick={onOpen}
          >
            {t("native.connect.which")}
          </Pick>
        )}
        {onLook !== null && (
          <Action type="button" disabled={looking || asking !== null} onClick={onLook}>
            <Going on={looking}>{t(looking ? "native.connect.looking" : "native.connect.again")}</Going>
          </Action>
        )}
      </Actions>
    </form>
  );
}

/** A bare name is a box on this network; anything else is as typed. */
export function asAddress(typed: string): string {
  const address = typed.trim();
  return /^[a-z0-9-]+$/i.test(address) && address !== "localhost" ? `${address}.local` : address;
}
