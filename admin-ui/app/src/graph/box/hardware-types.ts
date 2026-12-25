/* Made by scripts/graph.ts from backend/graphql/hardware.graphql: change that. */

export interface LabCatalogue {
  /** Whether this box orders hardware at all. */
  enabled: boolean;
  available: boolean | null;
  /** noOfficialEdge or notSold. */
  reason: string | null;
  /** What the edge sells, as it sent it. */
  catalogue: unknown;
}

export interface LabOrder {
  available: boolean;
  order_id: string | null;
  /** In hundredths of the currency. */
  amount: number | null;
  currency: string | null;
  chains: LabChain[] | null;
}

export interface LabChain {
  network: string;
  name: string;
  /** evm or solana. */
  family: string;
  /** Null on a network that is not EVM. */
  chain_id: number | null;
  usdc: string;
  /** The escrow contract, or null where there is none. */
  pay: string | null;
  treasury: string;
}

export interface LabOrderInput {
  items: LabOrderItemInput[];
  ship: LabShipInput;
  /** The wallet that pays. */
  from: string;
}

export interface LabOrderItemInput {
  sku: string;
  quantity: number;
}

export interface LabShipInput {
  name: string;
  street: string;
  city: string;
  postal: string;
  country: string;
}

export interface LabOrderPaid {
  available: boolean;
  order_id: string | null;
  paid: boolean | null;
}

export interface LabOrderPayInput {
  order_id: string;
  tx: string;
  network?: string | null;
}
