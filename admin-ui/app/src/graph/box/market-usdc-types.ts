/* Made by scripts/graph.ts from backend/graphql/market-usdc.graphql: change that. */

export interface UsdcPublic {
  test: boolean;
  /** The chain id an EVM payout signature names; null with no EVM chain. */
  chain_id: number | null;
  /** The network a Solana payout signature names; null with no Solana. */
  solana: string | null;
  chains: UsdcChain[];
  /** Where ENS names can be looked up through the relay, when the edge can. */
  ens_chain_id: number | null;
  /** Dollar prices of the fee coins, micro-dollars per whole coin as text, when the edge has a fresh one. Ranks networks by what their fee costs. */
  prices: UsdcPublicPrices | null;
  /** Who sells USDC on Base for euros through this edge, when anyone does. */
  onramp: string | null;
}

export interface UsdcChain {
  /** `base-sepolia`, `arbitrum-sepolia`, `solana-devnet`, ... */
  network: string;
  name: string;
  /** evm or solana. */
  family: string;
  /** EVM chain id; null on Solana. */
  chain_id: number | null;
  /** Circle's USDC: an 0x address, or the SPL mint on Solana. */
  usdc: string;
  /** The escrow payments wait in: LososEscrow on an EVM chain, the escrow program on Solana. Null on Solana when the edge takes direct transfers. */
  pay: string | null;
  treasury: string;
}

export interface UsdcPublicPrices {
  eth: string | null;
  sol: string | null;
}

export interface CoinAddresses {
  btc: string | null;
  xmr: string | null;
  zec: string | null;
}

export interface StablecoinInvoice {
  order_id: string;
  order_id_hash: string;
  /** What the wallet pays, USDC base units (millionths of a dollar). */
  gross: string;
  /** The whole fee the escrow or the split sends the treasury, `fee_offset` included. */
  fee: string;
  /** The part of `fee` that pays the seller's platform fees owed on coin sales. The buyer pays `gross` either way. */
  fee_offset: string | null;
  /** Unix seconds. The order holds its units until then; start no payment after it. */
  pay_before: number;
  /** Unix seconds, the `deadline` of the escrow's `pay` on either family: after it the buyer can take a deposit the edge never released back. A direct transfer on Solana ignores it. */
  deadline: number;
  /** Each network with the seller's address there and, where the payment is held in escrow, the two boxes' escrow keys the wallet names. */
  chains: StablecoinInvoiceChain[];
  /** Coins other than USDC the seller takes for this order. */
  coins: string[] | null;
}

export interface StablecoinInvoiceChain {
  /** `base-sepolia`, `arbitrum-sepolia`, `solana-devnet`, ... */
  network: string;
  name: string;
  /** evm or solana. */
  family: string;
  /** EVM chain id; null on Solana. */
  chain_id: number | null;
  /** Circle's USDC: an 0x address, or the SPL mint on Solana. */
  usdc: string;
  /** The escrow payments wait in: LososEscrow on an EVM chain, the escrow program on Solana. Null on Solana when the edge takes direct transfers. */
  pay: string | null;
  treasury: string;
  seller: string;
  buyer_box: string | null;
  seller_box: string | null;
}

export interface MarketListingCreateInput {
  /** storage or compute; vmListingCreate offers machines. */
  kind: string;
  /** Minor units of the currency for one GiB-month or vCPU-hour. */
  unit_price: number;
  /** How many GiB-months or vCPU-hours to offer. */
  capacity: number;
}

export interface MarketListingCloseInput {
  listing_id: string;
}

export interface MarketOrderInput {
  listing_id: string;
  /** In the listing's unit: GiB-months or vCPU-hours. */
  quantity: number;
}
