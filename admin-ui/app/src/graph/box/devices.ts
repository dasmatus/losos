/* Made by scripts/graph.ts from backend/graphql/devices.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { DeviceBackups, DeviceBackupsInput, DeviceCredential, DeviceCredentialInput, JoinedComputerInput, JoinedComputerToken, JoinedComputers, Removed, Schizo, SchizoInput } from "./devices-types";

/** Whether schizo mode is on, and the computers it reaches. */
export function schizoStatus<T = Schizo>(options: AskOptions = {}): Promise<T> {
  return box.ask("schizoStatus", "query schizoStatus { schizoStatus { on full since devices { id name seen wiped onion } wipe { id at } } }", {}, options);
}

/** The LosOS Desktop computers joined to this box, without tokens. */
export function joinedComputers<T = JoinedComputers>(options: AskOptions = {}): Promise<T> {
  return box.ask("joinedComputers", "query joinedComputers { joinedComputers { computers { id device joinedBy created lastUsed } } }", {}, options);
}

/** Turns schizo mode on or off. */
export function schizoSet<T = Schizo>(given: { input: SchizoInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("schizoSet", "mutation schizoSet($input: SchizoInput!) { schizoSet(input: $input) { on full since devices { id name seen wiped onion } wipe { id at } } }", given, options);
}

/** Makes the credentials a computer's backups need. */
export function deviceBackups<T = DeviceBackups>(given: { input: DeviceBackupsInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("deviceBackups", "mutation deviceBackups($input: DeviceBackupsInput!) { deviceBackups(input: $input) { cloud { user appPassword token path } repos { user appPassword token path } reposOff problems } }", given, options);
}

/** Joins a LosOS Desktop computer to this box. */
export function joinedComputerAdd<T = JoinedComputerToken>(given: { input: JoinedComputerInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("joinedComputerAdd", "mutation joinedComputerAdd($input: JoinedComputerInput!) { joinedComputerAdd(input: $input) { token computer { id device joinedBy created lastUsed } } }", given, options);
}

/** Take a joined computer out; its token stops at once. */
export function joinedComputerRemove<T = Removed>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("joinedComputerRemove", "mutation joinedComputerRemove($id: String!) { joinedComputerRemove(id: $id) { removed } }", given, options);
}

/** Makes an app password or a token for one of the computers. */
export function deviceCredential<T = DeviceCredential>(given: { kind: string; input: DeviceCredentialInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("deviceCredential", "mutation deviceCredential($kind: String!, $input: DeviceCredentialInput!) { deviceCredential(kind: $kind, input: $input) { user appPassword token path } }", given, options);
}
