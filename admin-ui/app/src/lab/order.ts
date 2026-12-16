/* Ordering the hardware a diagram shows. Only in the copy a box serves at /diagrams/,
 * and only when the box has `losos.lab.ordering.enable`: lososd answers
 * GET /api/lab/order with `enabled: false` otherwise, and Diagrams draws
 * nothing. The catalogue comes from the official edge through lososd; the
 * order carries the shipping address, and is paid in USDC from the page
 * (pay-usdc.ts). */

import type { Invoice } from "./pay-usdc";

const TOKEN_KEY = "losos-token";

export interface CatalogueItem {
  sku: string;
  name: string;
  detail: string;
  /** Minor units of `currency`. */
  unit_amount: number;
}

export interface Catalogue {
  currency: string;
  countries: string[];
  items: CatalogueItem[];
}

export type Ordering =
  | { enabled: false }
  | { enabled: true; available: false; reason: "noOfficialEdge" | "notSold" }
  | { enabled: true; available: true; catalogue: Catalogue };

/** The device types the Lab counts for each sku the edge sells. */
export const SKU_OF_TYPE: Record<string, string> = { box: "box", "edge-local": "gateway" };

/** The spare key the admin page keeps for this tab, else nothing: the LosOS
 *  Login cookie goes with every request on its own. */
function auth(): Record<string, string> {
  try {
    const key = window.sessionStorage.getItem(TOKEN_KEY);
    return key ? { Authorization: "Bearer " + key } : {};
  } catch {
    return {};
  }
}

/** Never throws: a box that does not answer reads as "off". */
export async function readOrdering(): Promise<Ordering> {
  try {
    const r = await fetch("/api/lab/order", { headers: auth(), cache: "no-store" });
    if (!r.ok) return { enabled: false };
    const body = (await r.json()) as Partial<Record<string, unknown>>;
    if (body["enabled"] !== true) return { enabled: false };
    const catalogue = body["catalogue"] as Catalogue | undefined;
    if (body["available"] === true && catalogue && Array.isArray(catalogue.items)) {
      return { enabled: true, available: true, catalogue };
    }
    const reason = body["reason"] === "noOfficialEdge" ? "noOfficialEdge" : "notSold";
    return { enabled: true, available: false, reason };
  } catch {
    return { enabled: false };
  }
}

export interface Shipping {
  name: string;
  street: string;
  city: string;
  postal: string;
  /** ISO 3166-1 alpha-2, one of the catalogue's countries. */
  country: string;
}

export type OrderResult = { invoice: Invoice } | { error: string };

async function post(path: string, body: unknown): Promise<{ ok: boolean; status: number; body: Partial<Record<string, unknown>> }> {
  const r = await fetch(path, {
    method: "POST",
    headers: { ...auth(), "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });
  return { ok: r.ok, status: r.status, body: (await r.json().catch(() => ({}))) as Partial<Record<string, unknown>> };
}

function problem(r: { status: number; body: Partial<Record<string, unknown>> }): string {
  if (r.status === 401) return "signedOut";
  const message = r.body["error"];
  return typeof message === "string" && message ? message : `HTTP ${r.status}`;
}

/** Place the order. The edge prices the cart; the answer is what to pay. */
export async function placeOrder(items: { sku: string; quantity: number }[], ship: Shipping, from: string): Promise<OrderResult> {
  try {
    const r = await post("/api/lab/order", { items, ship, from });
    const chains = r.body["chains"];
    if (r.ok && typeof r.body["order_id"] === "string" && Array.isArray(chains)) return { invoice: r.body as unknown as Invoice };
    return { error: problem(r) };
  } catch (e) {
    return { error: e instanceof Error ? e.message : String(e) };
  }
}

/** Tell the edge which transfer paid the order. A transfer not yet deep
 *  enough is asked about again for a minute. Null once it counts. */
export async function confirmPaid(orderId: string, tx: string, network: string): Promise<string | null> {
  const until = Date.now() + 60_000;
  for (;;) {
    try {
      const r = await post("/api/lab/order/pay", { order_id: orderId, tx, network });
      if (r.ok && r.body["paid"] === true) return null;
      const why = problem(r);
      if (r.status !== 409 || !/another block|not on chain yet/.test(why) || Date.now() > until) return why;
    } catch (e) {
      if (Date.now() > until) return e instanceof Error ? e.message : String(e);
    }
    await new Promise((done) => setTimeout(done, 2_000));
  }
}

/** A price in minor units, in the page's language. */
export function money(minor: number, currency: string, locale: string): string {
  return new Intl.NumberFormat(locale, { style: "currency", currency: currency.toUpperCase() }).format(minor / 100);
}
