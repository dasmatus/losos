import type { OptionDoc } from "@/lib/api";

/** Lower-case and strip diacritics, as the sidebar's search does. */
export function fold(text: string): string {
  return text
    .toLowerCase()
    .normalize("NFD")
    .replace(/[̀-ͯ]/g, "");
}

export function matches(option: Pick<OptionDoc, "name" | "group" | "description" | "nixType">, query: string): boolean {
  if (query.length === 0) return true;
  const haystack = fold(`losos.${option.name} ${option.group} ${option.description} ${option.nixType}`);
  return query.split(/\s+/).every((term) => haystack.includes(term));
}
