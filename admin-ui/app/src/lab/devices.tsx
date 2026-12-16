/* Device cards: a text card whose words are the device's name and whose
 * `losos.device.type` says what it is. Obsidian shows such a card as its
 * words; this editor adds the kind's icon and name. The order dialog counts
 * them (order.ts). */

import type { MessageKey } from "@/lib/i18n";
import type { IconComponent } from "@/lib/icon";
import { ChartNetwork, Globe, Laptop, Router, Server, ShieldCheck, ShieldGlobe, Wifi } from "@keyline-icons/react";

export interface DeviceKind {
  key: string;
  name: MessageKey;
  icon: IconComponent;
}

export function deviceKinds(): DeviceKind[] {
  return [
    { key: "box", name: "dg.device.box", icon: Server },
    { key: "edge-local", name: "dg.device.edgeLocal", icon: ShieldGlobe },
    { key: "edge-official", name: "dg.device.edgeOfficial", icon: ShieldCheck },
    { key: "laptop", name: "dg.device.laptop", icon: Laptop },
    { key: "router", name: "dg.device.router", icon: Router },
    { key: "switch", name: "dg.device.switch", icon: ChartNetwork },
    { key: "ap", name: "dg.device.ap", icon: Wifi },
    { key: "internet", name: "dg.device.internet", icon: Globe },
  ];
}

/** The kind a card's `losos` keys name, if it is a device this editor knows. */
export function deviceOf(losos: Record<string, unknown> | undefined): DeviceKind | null {
  const d = losos?.["device"];
  if (typeof d !== "object" || d === null) return null;
  const type = (d as { type?: unknown }).type;
  return deviceKinds().find((k) => k.key === type) ?? null;
}
