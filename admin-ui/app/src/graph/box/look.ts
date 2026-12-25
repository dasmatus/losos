/* Made by scripts/graph.ts from backend/graphql/look.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { HandWidgetDraftInput, Look, LookPatchInput, LookWidgetRemove, LookWidgetSave } from "./look-types";

/** The person's background, veil and widgets. */
export function lookRead<T = Look>(options: AskOptions = {}): Promise<T> {
  return box.ask("lookRead", "query lookRead { lookRead { version background { kind name version contentType url } veil personal widgets { id name span files { name content } } shipped limits { widgets nameChars widgetBytes files fileNameChars fileKinds imageBytes veil { min max } } } }", {}, options);
}

/** Choose the person's background, veil, or both. */
export function lookUpdate<T = Look>(given: { input: LookPatchInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("lookUpdate", "mutation lookUpdate($input: LookPatchInput!) { lookUpdate(input: $input) { version background { kind name version contentType url } veil personal widgets { id name span files { name content } } shipped limits { widgets nameChars widgetBytes files fileNameChars fileKinds imageBytes veil { min max } } } }", given, options);
}

/** Delete the person's uploaded background and go back to plain. */
export function lookBackgroundPlain<T = Look>(options: AskOptions = {}): Promise<T> {
  return box.ask("lookBackgroundPlain", "mutation lookBackgroundPlain { lookBackgroundPlain { version background { kind name version contentType url } veil personal widgets { id name span files { name content } } shipped limits { widgets nameChars widgetBytes files fileNameChars fileKinds imageBytes veil { min max } } } }", {}, options);
}

/** Add a hand-written widget, or replace the one its id names. */
export function lookWidgetSave<T = LookWidgetSave>(given: { input: HandWidgetDraftInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("lookWidgetSave", "mutation lookWidgetSave($input: HandWidgetDraftInput!) { lookWidgetSave(input: $input) { widget { id name span files { name content } } } }", given, options);
}

/** Remove a hand-written widget. */
export function lookWidgetRemove<T = LookWidgetRemove>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("lookWidgetRemove", "mutation lookWidgetRemove($id: String!) { lookWidgetRemove(id: $id) { deleted } }", given, options);
}
