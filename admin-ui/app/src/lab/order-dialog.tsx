/* The order dialog: the boxes and gateways on the canvas as a cart, priced
 * by the official edge's catalogue, shipped to the address given here and
 * paid in USDC from the box's wallet. Drawn only when lososd says ordering
 * is on (order.ts). */

import * as React from "react";
import { KeylineIcon } from "@/lib/icon";

import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Spinner } from "@/components/ui/spinner";
import { intlTag } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { confirmPaid, money, placeOrder, type Shipping, SKU_OF_TYPE } from "./order";
import { OrderCart } from "./order-cart";
import { emptyShipping, OrderShip, shippingComplete } from "./order-ship";
import { findPayer, type Payer, pickChain, sendTransfer } from "./pay-usdc";
import { deviceOf } from "./devices";
import { useDiagram } from "./store";
import { Info } from "@keyline-icons/react";

type Step = "cart" | "ship" | "paid";

/** How many of each sku the setup on the canvas has. */
function counted(types: string[]): Record<string, number> {
  const out: Record<string, number> = {};
  for (const type of types) {
    const sku = SKU_OF_TYPE[type];
    if (sku) out[sku] = (out[sku] ?? 0) + 1;
  }
  return out;
}

export function OrderDialog({ open, onOpenChange }: { open: boolean; onOpenChange: (open: boolean) => void }) {
  const s = useDiagram();
  const t = useT();
  const titleId = React.useId();
  const descId = React.useId();
  const ordering = s.ordering;
  const catalogue = ordering?.enabled && ordering.available ? ordering.catalogue : null;
  const [quantities, setQuantities] = React.useState<Record<string, number>>({});
  const [step, setStep] = React.useState<Step>("cart");
  const [ship, setShip] = React.useState<Shipping>(emptyShipping(""));
  const [payer, setPayer] = React.useState<Payer | null | undefined>(undefined);
  const [password, setPassword] = React.useState("");
  const [busy, setBusy] = React.useState(false);
  const [problem, setProblem] = React.useState<string | null>(null);

  const types = s.snap.nodes.map((n) => deviceOf(n.losos)?.key).filter((k): k is string => k !== undefined);
  const onCanvas = counted(types);
  // Every opening starts again from the canvas.
  const typesKey = types.join(",");
  const firstCountry = catalogue?.countries[0] ?? "";
  React.useEffect(() => {
    if (!open) return;
    setQuantities(counted(typesKey ? typesKey.split(",") : []));
    setStep("cart");
    setShip(emptyShipping(firstCountry));
    setPassword("");
    setProblem(null);
    setBusy(false);
  }, [open, typesKey, firstCountry]);
  React.useEffect(() => {
    if (step === "ship" && payer === undefined) void findPayer().then(setPayer);
  }, [step, payer]);

  if (!ordering?.enabled) return null;
  const locale = intlTag();
  const lines = catalogue ? catalogue.items.map((item) => ({ item, quantity: quantities[item.sku] ?? 0 })) : [];
  const total = lines.reduce((sum, l) => sum + l.item.unit_amount * l.quantity, 0);
  const ready = shippingComplete(ship) && !!payer && (payer.kind === "browser" || password.length > 0);

  const pay = async () => {
    if (!payer) return;
    setBusy(true);
    setProblem(null);
    try {
      const items = lines.filter((l) => l.quantity > 0).map((l) => ({ sku: l.item.sku, quantity: l.quantity }));
      const placed = await placeOrder(items, ship, payer.address);
      if ("error" in placed) throw new Error(placed.error);
      const chain = await pickChain(placed.invoice, payer.address);
      if (!chain) throw new Error("no network");
      const tx = await sendTransfer(placed.invoice, chain, payer, password);
      const refused = await confirmPaid(placed.invoice.order_id, tx, chain.network);
      if (refused) throw new Error(refused);
      setStep("paid");
    } catch (e) {
      setProblem(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(false);
    }
  };

  return (
    <Dialog
      open={open}
      onOpenChange={(next) => !busy && onOpenChange(next)}
      dismissible={!busy}
      labelledBy={titleId}
      describedBy={descId}
      dialogClassName="w-[min(34rem,calc(100vw-2rem))]"
      data-testid="order-dialog"
    >
      <DialogHeader>
        <DialogTitle id={titleId}>{t(step === "ship" ? "dg.order.shipTitle" : "dg.order.title")}</DialogTitle>
        <DialogDescription id={descId}>
          {t("dg.order.counted", {
            boxes: t("dg.order.boxes", { count: onCanvas["box"] ?? 0 }),
            gateways: t("dg.order.gateways", { count: onCanvas["gateway"] ?? 0 }),
          })}
        </DialogDescription>
      </DialogHeader>
      <DialogBody className="flex flex-col gap-3">
        {!ordering.available ? (
          <Alert variant="warn" data-testid="order-unavailable">
            <KeylineIcon icon={Info} size={17} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            <AlertDescription>{t(ordering.reason === "noOfficialEdge" ? "dg.order.noOfficialEdge" : "dg.order.notSold")}</AlertDescription>
          </Alert>
        ) : step === "paid" ? (
          <Alert data-testid="order-paid">
            <KeylineIcon icon={Info} size={17} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            <AlertDescription>{t("dg.order.paid", { name: ship.name, city: ship.city })}</AlertDescription>
          </Alert>
        ) : step === "cart" ? (
          <OrderCart
            catalogue={ordering.catalogue}
            lines={lines}
            total={total}
            locale={locale}
            disabled={busy}
            onQuantity={(sku, n) => setQuantities((q) => ({ ...q, [sku]: n }))}
          />
        ) : (
          <OrderShip
            ship={ship}
            onShip={setShip}
            countries={ordering.catalogue.countries}
            locale={locale}
            payer={payer}
            password={password}
            onPassword={setPassword}
            disabled={busy}
          />
        )}
        {problem && (
          <Alert variant="crit" role="alert">
            <KeylineIcon icon={Info} size={17} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            <AlertDescription>{t("dg.order.failed", { detail: problem })}</AlertDescription>
          </Alert>
        )}
      </DialogBody>
      <DialogFooter>
        {step === "paid" ? (
          <Button onClick={() => onOpenChange(false)}>{t("dg.order.done")}</Button>
        ) : (
          <Button variant="secondary" disabled={busy} onClick={() => (step === "ship" ? setStep("cart") : onOpenChange(false))}>
            {t(step === "ship" ? "dg.order.back" : "dg.order.cancel")}
          </Button>
        )}
        {ordering.available && step === "cart" && (
          <Button disabled={total === 0} onClick={() => setStep("ship")} data-testid="order-next">
            {t("dg.order.next")}
          </Button>
        )}
        {ordering.available && step === "ship" && (
          <Button disabled={busy || !ready} onClick={() => void pay()} data-testid="order-pay">
            {busy && <Spinner size={15} />}
            {busy ? t("dg.order.paying") : t("dg.order.pay", { amount: money(total, ordering.catalogue.currency, locale) })}
          </Button>
        )}
      </DialogFooter>
    </Dialog>
  );
}
