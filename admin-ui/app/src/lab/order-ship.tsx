/* The shipping step of the order dialog: the address, the countries the
 * edge ships to, and the wallet that pays. */

import { Alert, AlertDescription } from "@/components/ui/alert";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { shortAddress } from "@/wallet/chains";
import type { Shipping } from "./order";
import type { Payer } from "./pay-usdc";
import { Info } from "@keyline-icons/react";

export function emptyShipping(country: string): Shipping {
  return { name: "", street: "", city: "", postal: "", country };
}

export function shippingComplete(ship: Shipping): boolean {
  return [ship.name, ship.street, ship.city, ship.postal, ship.country].every((line) => line.trim() !== "");
}

function Line({ id, label, value, onChange, disabled, type = "text", auto }: {
  id: keyof Shipping | "password";
  label: string;
  value: string;
  onChange: (value: string) => void;
  disabled: boolean;
  type?: string;
  auto: string;
}) {
  return (
    <div className="flex flex-col gap-1.5">
      <Label htmlFor={`order-${id}`}>{label}</Label>
      <Input
        id={`order-${id}`}
        type={type}
        autoComplete={auto}
        maxLength={120}
        value={value}
        disabled={disabled}
        onChange={(e) => onChange(e.target.value)}
        data-testid={`order-${id}`}
      />
    </div>
  );
}

export function OrderShip({ ship, onShip, countries, locale, payer, password, onPassword, disabled }: {
  ship: Shipping;
  onShip: (ship: Shipping) => void;
  countries: string[];
  locale: string;
  payer: Payer | null | undefined;
  password: string;
  onPassword: (password: string) => void;
  disabled: boolean;
}) {
  const t = useT();
  const names = new Intl.DisplayNames([locale], { type: "region" });
  const set = (key: keyof Shipping) => (value: string) => onShip({ ...ship, [key]: value });
  return (
    <div className="flex flex-col gap-3">
      <Line id="name" label={t("lab.order.name")} value={ship.name} onChange={set("name")} disabled={disabled} auto="shipping name" />
      <Line id="street" label={t("lab.order.street")} value={ship.street} onChange={set("street")} disabled={disabled} auto="shipping street-address" />
      <div className="grid grid-cols-[minmax(0,1fr)_8rem] gap-3">
        <Line id="city" label={t("lab.order.city")} value={ship.city} onChange={set("city")} disabled={disabled} auto="shipping address-level2" />
        <Line id="postal" label={t("lab.order.postal")} value={ship.postal} onChange={set("postal")} disabled={disabled} auto="shipping postal-code" />
      </div>
      <div className="flex flex-col gap-1.5">
        <Label htmlFor="order-country">{t("lab.order.country")}</Label>
        <NativeSelect id="order-country" value={ship.country} disabled={disabled} onChange={(e) => set("country")(e.target.value)} data-testid="order-country">
          {countries.map((c) => (
            <NativeSelectOption key={c} value={c}>
              {names.of(c) ?? c}
            </NativeSelectOption>
          ))}
        </NativeSelect>
      </div>
      {payer === null ? (
        <Alert variant="warn" data-testid="order-no-wallet">
          <KeylineIcon icon={Info} size={17} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          <AlertDescription>
            {t("lab.order.noWallet")} <a className="underline" href="/settings/market">{t("lab.order.openMarket")}</a>
          </AlertDescription>
        </Alert>
      ) : payer ? (
        <div className="flex flex-col gap-3 border-t border-hair pt-3">
          <div className="flex items-baseline justify-between gap-3 text-[14px]">
            <span className="font-semibold">{t("lab.order.from")}</span>
            <span className="tabular-nums" data-testid="order-payer">
              {t(payer.kind === "box" ? "lab.order.fromBox" : "lab.order.fromBrowser", { address: shortAddress(payer.address) })}
            </span>
          </div>
          {payer.kind === "box" && (
            <Line id="password" type="password" label={t("lab.order.password")} value={password} onChange={onPassword} disabled={disabled} auto="current-password" />
          )}
        </div>
      ) : null}
    </div>
  );
}
