import { getTag } from "@/lib/api";

/** One assistant an add-on or a skill can go to. */
export interface AssistantOption {
  slug: string;
  display: string;
}

/** The box's own assistant, which is there even when the list is not. */
function lososTag(): AssistantOption[] {
  return [{ slug: "losos-tag", display: "LosOS Tag" }];
}

/** The assistants that are switched on (GET /api/tag). */
export async function loadAssistants(): Promise<AssistantOption[]> {
  try {
    const view = await getTag();
    const options = (Array.isArray(view.assistants) ? view.assistants : [])
      .filter((assistant) => assistant.enabled !== false && assistant.slug.trim() !== "")
      .map(({ slug, display }) => ({ slug: slug.trim(), display: display?.trim() ? display : slug.trim() }));
    return options.length > 0 ? options : lososTag();
  } catch {
    return lososTag();
  }
}
