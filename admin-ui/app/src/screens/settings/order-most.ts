import type { MarketShelfListing } from "@/lib/api";

enum Most {
  /** The largest volume a box makes; the edge refuses more in one order. */
  StorageGib = 4096,
}

/** The most units one order for `listing` can take. */
export function mostPerOrder(listing: MarketShelfListing): number {
  if (listing.kind !== "storage") return listing.available;
  return Math.min(listing.available, Most.StorageGib);
}
