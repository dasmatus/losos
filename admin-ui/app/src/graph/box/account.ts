/* Made by scripts/graph.ts from backend/graphql/account.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { Account, AccountUpdate, AccountUpdateInput, Me, PostSetPasswordInput, PostWindowsShareInput, SetPassword, WindowsShare } from "./account-types";

/** The LosOS account these tools act as, its role, and the sections it may use. */
export function whoami<T = Me>(options: AskOptions = {}): Promise<T> {
  return box.ask("whoami", "query whoami { whoami { name displayName picture banner accent accentChosen groups admin spareKey companion edge sections standalone managedBy { url name } locked shared role roleName reports } }", {}, options);
}

/** Whether the box's Windows shares are on, and whether Windows takes the person's LosOS password yet. */
export function windowsShares<T = WindowsShare>(options: AskOptions = {}): Promise<T> {
  return box.ask("windowsShares", "query windowsShares { windowsShares { on ready held share host } }", {}, options);
}

/** The person's own account: name, email, second factors, when their password runs out, and what holds them. */
export function accountRead<T = Account>(options: AskOptions = {}): Promise<T> {
  return box.ask("accountRead", "query accountRead { accountRead { name displayName email factors { app passkeys } passwordSetAt passwordExpiresAt rules { twoFactor passwordDays } locked } }", {}, options);
}

/** Sets the person's own password. */
export function passwordSet<T = SetPassword>(given: { input: PostSetPasswordInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("passwordSet", "mutation passwordSet($input: PostSetPasswordInput!) { passwordSet(input: $input) { name user changed } }", given, options);
}

/** Sets the password Windows signs in with. */
export function windowsSharesSet<T = WindowsShare>(given: { input: PostWindowsShareInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("windowsSharesSet", "mutation windowsSharesSet($input: PostWindowsShareInput!) { windowsSharesSet(input: $input) { on ready held share host } }", given, options);
}

/** Change the person's own display name. */
export function accountUpdate<T = AccountUpdate>(given: { input: AccountUpdateInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("accountUpdate", "mutation accountUpdate($input: AccountUpdateInput!) { accountUpdate(input: $input) { name displayName } }", given, options);
}
