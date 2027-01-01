/* Made by scripts/graph.ts from edge/graph/graphql-manage/fleet.graphql: change that. */

import { manage, type AskOptions } from "../manage";
import type { Fleet, FleetBoxSettings, FleetSetInput } from "./fleet-types";

/** Every setting of the boxes joined to this gateway, with the value it keeps on all of them, and how far each box is. */
export function fleet<T = Fleet>(options: AskOptions = {}): Promise<T> {
  return manage.ask("fleet", "query fleet { fleet { options { name group editor { kind pattern form min max values inner { kind pattern form min max values inner { kind pattern form min max values inner { kind pattern form min max values reason } reason } reason } reason } nixType description default defaultText current danger fixed readOnly hidden set needs perBox decided mixed } boxes { id state message own } } }", {}, options);
}

/** The settings as one box has them, with the values set for it alone. */
export function fleetBox<T = FleetBoxSettings>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return manage.ask("fleetBox", "query fleetBox($id: String!) { fleetBox(id: $id) { options { name group editor { kind pattern form min max values inner { kind pattern form min max values inner { kind pattern form min max values inner { kind pattern form min max values reason } reason } reason } reason } nixType description default defaultText current danger fixed readOnly hidden set needs perBox decided mixed } } }", given, options);
}

/** Set options on every box, now and when one joins later. An option's name has a dot in it, which GraphQL takes only in a variable: `mutation($input: FleetSetInput!)`. */
export function fleetSet<T = Fleet>(given: { input: FleetSetInput }, options: AskOptions = {}): Promise<T> {
  return manage.ask("fleetSet", "mutation fleetSet($input: FleetSetInput!) { fleetSet(input: $input) { options { name group editor { kind pattern form min max values inner { kind pattern form min max values inner { kind pattern form min max values inner { kind pattern form min max values reason } reason } reason } reason } nixType description default defaultText current danger fixed readOnly hidden set needs perBox decided mixed } boxes { id state message own } } }", given, options);
}

/** Set options on one box alone, over the shared value. */
export function fleetBoxSet<T = FleetBoxSettings>(given: { id: string; input: FleetSetInput }, options: AskOptions = {}): Promise<T> {
  return manage.ask("fleetBoxSet", "mutation fleetBoxSet($id: String!, $input: FleetSetInput!) { fleetBoxSet(id: $id, input: $input) { options { name group editor { kind pattern form min max values inner { kind pattern form min max values inner { kind pattern form min max values inner { kind pattern form min max values reason } reason } reason } reason } nixType description default defaultText current danger fixed readOnly hidden set needs perBox decided mixed } } }", given, options);
}
