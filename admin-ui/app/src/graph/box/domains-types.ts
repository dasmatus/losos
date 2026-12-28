/* Made by scripts/graph.ts from backend/graphql/domains.graphql: change that. */

export interface HiddenAddresses {
  box: HiddenPair;
  edge: HiddenPair;
}

export interface HiddenPair {
  tor: string | null;
  i2p: string | null;
}

export interface Domains {
  available: boolean;
  reason: string | null;
  eligible: boolean | null;
  /** `<label>.<zone>`: what a CNAME points at. Null until eligible. */
  target: string | null;
  /** The edge's addresses, for a domain at a zone apex. */
  addresses: string[] | null;
  max_domains: number | null;
  domains: CustomDomain[] | null;
  /** This box's id on the edge and the edge's zone, which the wallet binding message names (`walletMessage`). This and the three below are absent from an edge that predates wallets. */
  box: string | null;
  zone: string | null;
  /** This box's names in the edge's zone; they carry the wallet record while one is bound. */
  names: string[] | null;
  wallet: BoundWallet | null;
}

export interface CustomDomain {
  domain: string;
  status: string;
  /** `_losos-challenge.<domain>`. */
  txt_name: string;
  /** Null while the market has no payout address or coin key for the box. */
  txt_value: string | null;
  txt_found: boolean;
  points_here: boolean;
  problem: string | null;
  checked_at: number | null;
  verified_at: number | null;
  /** The wallet record at the domain itself, while a wallet is bound: `found` means ENS resolves the domain to the wallet. Absent from an edge that predates wallets. */
  wallet: string | null;
}

export interface BoundWallet {
  address: string;
  bound_at: number;
  /** The TXT value (`ENS1 …`) at the box's names, and for the owner's own domains. */
  record: string;
  /** What public DNS showed of each of the box's names when the edge last looked: `found` means a buyer's wallet finds it. A name not looked up yet is absent, and so is the map on an edge that predates the check. */
  published: unknown;
  published_at: number | null;
}

export interface DomainClaimInput {
  domain: string;
}

export interface DomainRemoveInput {
  domain: string;
}

export interface PostDomainWalletInput {
  address?: string | null;
  signature?: string | null;
}
