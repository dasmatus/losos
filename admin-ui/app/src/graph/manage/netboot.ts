/* Made by scripts/graph.ts from edge/graph/graphql-manage/netboot.graphql: change that. */

import { manage, type AskOptions } from "../manage";
import type { NewPcAcceptInput, NewPcs, NewPcsOpenInput } from "./netboot-types";

/** The PCs that asked to boot from the network, and the boxes that offer them an image. */
export function newPcs<T = NewPcs>(options: AskOptions = {}): Promise<T> {
  return manage.ask("newPcs", "query newPcs { newPcs { available open boxes { name state } pcs { mac model askedAt state used from } } }", {}, options);
}

/** Install PCs that boot from the network, or stop. One with empty disks installs by itself. */
export function newPcsOpen<T = NewPcs>(given: { input: NewPcsOpenInput }, options: AskOptions = {}): Promise<T> {
  return manage.ask("newPcsOpen", "mutation newPcsOpen($input: NewPcsOpenInput!) { newPcsOpen(input: $input) { available open boxes { name state } pcs { mac model askedAt state used from } } }", given, options);
}

/** Install LosOS on a PC whose disks hold data, which erases them. */
export function newPcAccept<T = NewPcs>(given: { mac: string; input: NewPcAcceptInput }, options: AskOptions = {}): Promise<T> {
  return manage.ask("newPcAccept", "mutation newPcAccept($mac: String!, $input: NewPcAcceptInput!) { newPcAccept(mac: $mac, input: $input) { available open boxes { name state } pcs { mac model askedAt state used from } } }", given, options);
}

/** Send a PC to its own disk from now on. */
export function newPcDecline<T = NewPcs>(given: { mac: string }, options: AskOptions = {}): Promise<T> {
  return manage.ask("newPcDecline", "mutation newPcDecline($mac: String!) { newPcDecline(mac: $mac) { available open boxes { name state } pcs { mac model askedAt state used from } } }", given, options);
}

/** Take a PC off the list. It is a new one when it asks again. */
export function newPcForget<T = NewPcs>(given: { mac: string }, options: AskOptions = {}): Promise<T> {
  return manage.ask("newPcForget", "mutation newPcForget($mac: String!) { newPcForget(mac: $mac) { available open boxes { name state } pcs { mac model askedAt state used from } } }", given, options);
}
