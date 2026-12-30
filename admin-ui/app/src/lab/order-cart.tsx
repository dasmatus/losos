/* The cart step of the order dialog: one row per item the edge sells, with
 * a stepper, its line total and the order's total. */

import { Explained } from "@/components/hint";
import { KeylineIcon } from "@/lib/icon";
import { Button } from "@/components/ui/button";
import { useT } from "@/lib/i18n-react";
import { type Catalogue, type CatalogueItem, money } from "./order";
import { Minus, Plus } from "@keyline-icons/react";

enum Cart {
  MaxQuantity = 20,
}

export interface CartLine {
  item: CatalogueItem;
  quantity: number;
}

function Stepper({ item, value, onChange, disabled }: { item: CatalogueItem; value: number; onChange: (n: number) => void; disabled: boolean }) {
  const t = useT();
  return (
    <div className="flex items-center gap-1.5">
      <Button variant="secondary" size="icon-sm" aria-label={t("dg.order.fewer", { name: item.name })} disabled={disabled || value <= 0} onClick={() => onChange(value - 1)}>
        <KeylineIcon icon={Minus} size={15} strokeWidth={1.8} color="currentColor" />
      </Button>
      <output
        className="w-7 text-center text-[14px] font-semibold tabular-nums"
        aria-label={t("dg.order.quantity", { name: item.name })}
        aria-live="polite"
        data-testid={`order-qty-${item.sku}`}
      >
        {value}
      </output>
      <Button
        variant="secondary"
        size="icon-sm"
        aria-label={t("dg.order.more", { name: item.name })}
        disabled={disabled || value >= Cart.MaxQuantity}
        onClick={() => onChange(value + 1)}
      >
        <KeylineIcon icon={Plus} size={15} strokeWidth={1.8} color="currentColor" />
      </Button>
    </div>
  );
}

export function OrderCart({
  catalogue,
  lines,
  total,
  locale,
  disabled,
  onQuantity,
}: {
  catalogue: Catalogue;
  lines: CartLine[];
  total: number;
  locale: string;
  disabled: boolean;
  onQuantity: (sku: string, quantity: number) => void;
}) {
  const t = useT();
  return (
    <>
      <ul className="flex flex-col divide-y divide-hair rounded-control border border-line">
        {lines.map(({ item, quantity }) => (
          <li key={item.sku} className="grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-4 gap-y-2 px-3.5 py-3 min-[520px]:grid-cols-[minmax(0,1fr)_auto_6.5rem]">
            <div className="min-w-0">
              <Explained text={item.detail}>
                <div className="w-fit max-w-full text-[14px] font-semibold">{item.name}</div>
              </Explained>
              <div className="text-[12.5px] text-ink tabular-nums">{money(item.unit_amount, catalogue.currency, locale)}</div>
            </div>
            <Stepper
              item={item}
              value={quantity}
              disabled={disabled}
              onChange={(n) => onQuantity(item.sku, Math.max(0, Math.min(Cart.MaxQuantity, n)))}
            />
            <div className="col-span-2 text-right text-[14px] tabular-nums min-[520px]:col-span-1">{money(item.unit_amount * quantity, catalogue.currency, locale)}</div>
          </li>
        ))}
      </ul>
      <div className="flex items-baseline justify-between px-1">
        <span className="text-[14px] font-semibold">{t("dg.order.total")}</span>
        <span className="text-[17px] font-semibold tabular-nums" data-testid="order-total">
          {money(total, catalogue.currency, locale)}
        </span>
      </div>
    </>
  );
}
