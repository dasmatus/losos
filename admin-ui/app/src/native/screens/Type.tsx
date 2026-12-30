import type * as React from "react";

import { Rich, useT } from "@/lib/i18n-react";
import { called, type Known } from "../boxes";
import { Action, Actions, NameField, Pick, Say } from "../kit";
import { Going } from "./Going";

/** The box's name, typed into the sentence. Boxes that answer meanwhile
 *  are in a list beside it. */
export function Type({
  address,
  onAddress,
  boxes,
  looking,
  asking,
  onOpen,
  onLook,
}: {
  address: string;
  onAddress: (address: string) => void;
  boxes: Known[];
  looking: boolean;
  asking: string | null;
  onOpen: (url: string) => void;
  onLook: () => void;
}) {
  const t = useT();
  const start = (event: React.FormEvent) => {
    event.preventDefault();
    onOpen(asAddress(address));
  };
  const field = (
    <NameField
      aria-label={t("native.connect.address")}
      placeholder="tidy-losos"
      value={address}
      onChange={(event) => onAddress(event.currentTarget.value)}
    />
  );
  const none = !looking && boxes.length === 0;
  return (
    <form aria-label={t("native.connect.title")} onSubmit={start}>
      <Say more={none ? t("native.connect.none") : t("native.connect.detail")}>
        <Rich k="native.connect.called" vars={{ name: field }} />
      </Say>
      <Actions>
        <Action primary type="submit" disabled={address.trim() === "" || asking !== null}>
          <Going on={asking !== null}>{t("native.connect.go")}</Going>
        </Action>
        {boxes.length > 0 && (
          <Pick
            className="first-choose"
            label={t("native.connect.which")}
            choices={boxes.map(({ url }) => ({ value: url, label: called(url) }))}
            disabled={asking !== null}
            onPick={onOpen}
          >
            {t("native.connect.which")}
          </Pick>
        )}
        <Action type="button" disabled={looking || asking !== null} onClick={onLook}>
          <Going on={looking}>{t(looking ? "native.connect.looking" : "native.connect.again")}</Going>
        </Action>
      </Actions>
    </form>
  );
}

/** A bare name is a box on this network; anything else is as typed. */
export function asAddress(typed: string): string {
  const address = typed.trim();
  return /^[a-z0-9-]+$/i.test(address) && address !== "localhost" ? `${address}.local` : address;
}
