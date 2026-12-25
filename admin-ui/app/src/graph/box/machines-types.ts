/* Made by scripts/graph.ts from backend/graphql/machines.graphql: change that. */

import type { MarketAccount, MarketShelfListing } from "./market-orders-types";

export interface Vms {
  available: boolean;
  reason: string | null;
  catalogue: VmCatalogue | null;
  /** Machine listings only. */
  listings: MarketShelfListing[] | null;
  account: MarketAccount | null;
  machines: VmMachine[] | null;
  /** Schizo mode is on, so the market is off for this box. Absent otherwise. */
  schizo: boolean | null;
}

export interface VmCatalogue {
  images: VmImage[];
  /** Systems that ship installer ISOs only, so are not offered yet. */
  installer_only: string[];
  not_offered: VmNotOffered[];
  shape: VmCatalogueShape;
  /** The platform's share of a machine sale: half. */
  fee_bps: number;
  max_replicas: number;
  max_upload_bytes: number;
  /** Whether a machine gets an https address on the edge. */
  published: boolean;
}

export interface VmImage {
  id: string;
  name: string;
  /** Quickemu's name for the system (`quickget <family>`), or `losos`. */
  family: string;
  /** Whether the image reads cloud-init. */
  cloud_init: boolean;
  efi: boolean;
  /** What one replica gets: the edge's size or the image's minimum. */
  disk_gib: number;
  memory_mib: number;
}

export interface VmNotOffered {
  family: string;
  why: string;
}

export interface VmCatalogueShape {
  cpu: number;
  memory_mib: number;
  disk_gib: number;
}

export interface VmImageCopies {
  /** Null when none is running and the last one was put away. */
  copy: VmImageCopy | null;
}

export interface VmImageCopy {
  id: string;
  name: string;
  /** Bytes in the file. */
  size: number;
  /** Bytes the edge has taken so far. */
  sent: number;
  /** `copying`, `stopping`, `stored` or `failed`. */
  state: string;
  /** The image's id on the edge, once stored. */
  upload_id: string | null;
  error: string | null;
}

export interface VmMachine {
  order_id: string;
  replicas: VmMachineReplica[];
}

export interface VmMachineReplica {
  name: string;
  status: string;
}

export interface VmOrderInput {
  listing_id: string;
  quantity: number;
  image: string;
  name: string;
  /** Cloud-init: a #cloud-config document or a script, at most 16 KiB. */
  user_data?: string | null;
}

export interface VmListingCreateInput {
  /** Minor units of the currency for one replica for a month. */
  unit_price: number;
  /** How many replicas to offer. */
  capacity: number;
}

export interface VmListingCloseInput {
  listing_id: string;
}

export interface VmImageRemoveInput {
  upload_id: string;
}

export interface VmImageCopyStartInput {
  /** The file, among your own in LosOS Cloud. */
  path: string;
  /** What the image is called on the Machines page. */
  name: string;
  efi?: boolean | null;
}
