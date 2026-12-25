/* Made by scripts/graph.ts from backend/graphql/domains.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { DomainClaimInput, DomainRemoveInput, Domains, HiddenAddresses, PostDomainWalletInput } from "./domains-types";

/** This box's Tor and I2P addresses. */
export function hiddenAddresses<T = HiddenAddresses>(options: AskOptions = {}): Promise<T> {
  return box.ask("hiddenAddresses", "query hiddenAddresses { hiddenAddresses { box { tor i2p } edge { tor i2p } } }", {}, options);
}

/** This box's own domains on the edge, and the DNS records to create for them. */
export function domainsList<T = Domains>(options: AskOptions = {}): Promise<T> {
  return box.ask("domainsList", "query domainsList { domainsList { available reason eligible target addresses max_domains domains { domain status txt_name txt_value txt_found points_here problem checked_at verified_at wallet } box zone names wallet { address bound_at record published published_at } } }", {}, options);
}

/** Claim a domain for this box. */
export function domainClaim<T = Domains>(given: { input: DomainClaimInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("domainClaim", "mutation domainClaim($input: DomainClaimInput!) { domainClaim(input: $input) { available reason eligible target addresses max_domains domains { domain status txt_name txt_value txt_found points_here problem checked_at verified_at wallet } box zone names wallet { address bound_at record published published_at } } }", given, options);
}

/** Give one of this box's domains up. */
export function domainRemove<T = Domains>(given: { input: DomainRemoveInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("domainRemove", "mutation domainRemove($input: DomainRemoveInput!) { domainRemove(input: $input) { available reason eligible target addresses max_domains domains { domain status txt_name txt_value txt_found points_here problem checked_at verified_at wallet } box zone names wallet { address bound_at record published published_at } } }", given, options);
}

/** Binds a wallet to the domains. */
export function domainWalletBind<T = Domains>(given: { input: PostDomainWalletInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("domainWalletBind", "mutation domainWalletBind($input: PostDomainWalletInput!) { domainWalletBind(input: $input) { available reason eligible target addresses max_domains domains { domain status txt_name txt_value txt_found points_here problem checked_at verified_at wallet } box zone names wallet { address bound_at record published published_at } } }", given, options);
}
