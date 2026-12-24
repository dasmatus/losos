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
}

export interface VmCatalogue {
  images: VmImage[];
  /** Systems that ship installer ISOs only, so are not offered yet. */
  installer_only: string[];
  not_offered: VmCatalogueNot_offeredItem[];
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

export interface VmCatalogueNot_offeredItem {
  family: string;
  why: string;
}

export interface VmCatalogueShape {
  cpu: number;
  memory_mib: number;
  disk_gib: number;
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
  user_data?: string | null;
}

export interface VmListingCreateInput {
  unit_price: number;
  capacity: number;
}

export interface VmListingCloseInput {
  listing_id: string;
}

export interface VmImageRemoveInput {
  upload_id: string;
}
