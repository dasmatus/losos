/* Made by scripts/graph.ts from backend/graphql/tag.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { PutTagClearance, PutTagClearanceInput, Suggestion, Tag, TagAnswer, TagArea2, TagAreaInput, TagAsk, TagAskInput, TagAskStop, TagAssistant2, TagAssistantInput, TagSkill2, TagSkillInput, TagSkillRemove } from "./tag-types";

/** LosOS Tag: the visibilities, areas, assistants and skills, the asks on the queue and past conversations. */
export function tagView<T = Tag>(options: AskOptions = {}): Promise<T> {
  return box.ask("tagView", "query tagView { tagView { levels areas { kind owner ref level } assistants { slug display prompt clearance owner enabled model color icon } skills { slug display prompt owner builtin } clearance jobs { id origin person assistant room question state answer error handoffs } conversations { id person assistant room question answer handoffs } } }", {}, options);
}

/** One LosOS Tag ask's state and its answer so far. */
export function tagAskRead<T = TagAnswer>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("tagAskRead", "query tagAskRead($id: String!) { tagAskRead(id: $id) { id state answer error } }", given, options);
}

/** Whether LosOS Tag is suggested in a chat room, and the unanswered questions there. */
export function tagSuggest<T = Suggestion>(given: { room: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("tagSuggest", "query tagSuggest($room: String!) { tagSuggest(room: $room) { suggest assistant } }", given, options);
}

/** Grade a piece of the box's data with a visibility; this changes who and what may read it. */
export function tagArea<T = TagArea2>(given: { input: TagAreaInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("tagArea", "mutation tagArea($input: TagAreaInput!) { tagArea(input: $input) { ok } }", given, options);
}

/** Add or replace a LosOS Tag assistant: name, prompt, clearance, colour and icon. */
export function tagAssistant<T = TagAssistant2>(given: { input: TagAssistantInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("tagAssistant", "mutation tagAssistant($input: TagAssistantInput!) { tagAssistant(input: $input) { ok } }", given, options);
}

/** Add or replace a LosOS Tag skill: instructions an ask carries. */
export function tagSkill<T = TagSkill2>(given: { input: TagSkillInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("tagSkill", "mutation tagSkill($input: TagSkillInput!) { tagSkill(input: $input) { ok } }", given, options);
}

/** Remove a LosOS Tag skill. */
export function tagSkillRemove<T = TagSkillRemove>(given: { slug: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("tagSkillRemove", "mutation tagSkillRemove($slug: String!) { tagSkillRemove(slug: $slug) { ok } }", given, options);
}

/** Sets the person's clearance for LosOS Tag. */
export function tagClearanceSet<T = PutTagClearance>(given: { input: PutTagClearanceInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("tagClearanceSet", "mutation tagClearanceSet($input: PutTagClearanceInput!) { tagClearanceSet(input: $input) { ok } }", given, options);
}

/** Ask LosOS Tag a question in the background; poll tag_ask_read for the answer. */
export function tagAsk<T = TagAsk>(given: { input: TagAskInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("tagAsk", "mutation tagAsk($input: TagAskInput!) { tagAsk(input: $input) { id state } }", given, options);
}

/** Stop one LosOS Tag ask. */
export function tagAskStop<T = TagAskStop>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("tagAskStop", "mutation tagAskStop($id: String!) { tagAskStop(id: $id) { ok } }", given, options);
}
