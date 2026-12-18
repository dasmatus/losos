/* Paying a hardware order: one plain USDC transfer from the box's own wallet,
 * or a browser extension's, to the edge's treasury, then the edge is told
 * which transaction paid it. The platform sells its own goods, so nothing is
 * held in escrow. Every chain call goes through the box's relay. */

import { createWalletClient, custom, type Address } from "viem";
import { ERC20, evmChain, evmClient, publicRpc, relay } from "@/wallet/chains";
import { lowFeeFields } from "@/wallet/fees";
import { accountFromPhrase, openPhrase, savedAddresses } from "@/wallet/hot";

export interface InvoiceChain {
  network: string;
  name: string;
  usdc: string;
  treasury: string;
}

/** The edge's answer to an order. `amount` is in cents. */
export interface Invoice {
  order_id: string;
  amount: number;
  currency: string;
  chains: InvoiceChain[];
}

/** Who pays: the wallet made on this box, opened with its password, or a
 *  browser extension's account. */
export type Payer = { kind: "box"; address: string } | { kind: "browser"; address: string };

interface Injected {
  request: (args: { method: string; params?: unknown[] }) => Promise<unknown>;
}

enum Wait {
  /** How long a sent transfer may take to be mined. */
  MinedMs = 120_000,
}

function injected(): Injected | null {
  return (window as unknown as { ethereum?: Injected }).ethereum ?? null;
}

/** USDC has six decimals and the edge counts cents. */
export function baseUnits(invoice: Invoice): bigint {
  return BigInt(invoice.amount) * 10_000n;
}

/** The box's own wallet when one is saved, else an extension's first
 *  account, else null: the owner sets a wallet up on the Market pane. */
export async function findPayer(): Promise<Payer | null> {
  const saved = await savedAddresses().catch(() => null);
  if (saved?.evm) return { kind: "box", address: saved.evm };
  const eth = injected();
  if (!eth) return null;
  const accounts = (await eth.request({ method: "eth_requestAccounts" }).catch(() => [])) as string[];
  return accounts[0] ? { kind: "browser", address: accounts[0] } : null;
}

/** The first chain on which `owner` holds the whole amount, else the first
 *  chain the edge offers. */
export async function pickChain(invoice: Invoice, owner: string): Promise<InvoiceChain | null> {
  const need = baseUnits(invoice);
  for (const chain of invoice.chains) {
    const held = await evmClient(chain.network)
      .readContract({ address: chain.usdc as Address, abi: ERC20, functionName: "balanceOf", args: [owner as Address] })
      .catch(() => 0n);
    if (held >= need) return chain;
  }
  return invoice.chains[0] ?? null;
}

/** Send the transfer and wait until it is mined. `password` opens the box's
 *  wallet. The transaction hash. */
export async function sendTransfer(invoice: Invoice, chain: InvoiceChain, payer: Payer, password: string): Promise<string> {
  const account = payer.kind === "box" ? accountFromPhrase(await openPhrase(password)) : undefined;
  const eth = injected();
  const viemChain = evmChain(chain.network);
  const from = (account?.address ?? payer.address) as Address;
  if (payer.kind === "browser" && eth) {
    const hexId = `0x${viemChain.id.toString(16)}`;
    await eth.request({ method: "wallet_switchEthereumChain", params: [{ chainId: hexId }] }).catch(() =>
      eth.request({
        method: "wallet_addEthereumChain",
        params: [{ chainId: hexId, chainName: viemChain.name, nativeCurrency: viemChain.nativeCurrency, rpcUrls: [publicRpc(chain.network)] }],
      }),
    );
  }
  const client = createWalletClient({
    account: account ?? from,
    chain: viemChain,
    transport: payer.kind === "browser" && eth ? custom(eth) : relay(chain.network),
  });
  const tx = await client.writeContract({
    address: chain.usdc as Address,
    abi: ERC20,
    functionName: "transfer",
    args: [chain.treasury as Address, baseUnits(invoice)],
    account: account ?? from,
    chain: viemChain,
    ...(await lowFeeFields(chain.network)),
  });
  const mined = await evmClient(chain.network).waitForTransactionReceipt({ hash: tx, timeout: Wait.MinedMs });
  if (mined.status !== "success") throw new Error("the transfer failed");
  return tx;
}
