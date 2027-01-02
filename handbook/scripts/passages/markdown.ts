/* A handbook page's Markdown as sections of plain sentences: what the box's
 * AI reads of it (scripts/passages.ts). Pictures, markup and front matter go;
 * a link keeps its words. */

export type Section = {heading: string; id: string; text: string};

/** A heading's words, without its declared id and its marks. */
function words(heading: string): string {
  return plain(heading.replace(/\s*\\?\{#[^}]+\}\s*$/, '')).trim();
}

/** The id Docusaurus gives a heading: the declared one, else GitHub's way of
 *  making one from its words, numbered when the page has it already. */
function idOf(heading: string, seen: Map<string, number>): string {
  const declared = /\{#([^}]+?)\\?\}\s*$/.exec(heading)?.[1];
  if (declared !== undefined) return declared;
  const slug = words(heading)
    .toLowerCase()
    .replace(/[^\p{L}\p{M}\p{N}\p{Pc}\- ]/gu, '')
    .replaceAll(' ', '-');
  const before = seen.get(slug);
  seen.set(slug, (before ?? -1) + 1);
  return before === undefined ? slug : `${slug}-${before + 1}`;
}

/** `markdown` without its tags and comments. What one pass leaves can join
 *  into a new one (`<<b>i>`), so it goes on until nothing changes. Code stays. */
function untagged(markdown: string): string {
  let text = markdown;
  let before: string;
  do {
    before = text;
    text = text.replace(
      /(```[\s\S]*?```|`[^`\n]*`)|<!--[\s\S]*?-->|<\/?[a-zA-Z][^<>]*>/g,
      (_, code?: string) => code ?? '',
    );
  } while (text !== before);
  return text;
}

/** Markdown as the words it shows. */
export function plain(markdown: string): string {
  return untagged(markdown)
    .replace(/!\[[^\]]*\]\([^)]*\)/g, '')
    .replace(/\[([^\]]*)\]\([^)]*\)/g, '$1')
    .replace(/\*\*([^*]+)\*\*/g, '$1')
    .replace(/^:::\w*(\[(.*)\])?$/gm, '$2')
    .replace(/^\|[\s:|-]+\|\n/gm, '')
    .replace(/\n{3,}/g, '\n\n')
    .trim();
}

/** A page's sections; the text before the first heading is the page's own. */
export function sectionsOf(source: string): Section[] {
  const body = source.replace(/^---\n[\s\S]*?\n---\n/, '').replace(/^import .* from .*;$/gm, '');
  const seen = new Map<string, number>();
  const sections: Section[] = [{heading: '', id: '', text: ''}];
  let fence = false;
  for (const line of body.split('\n')) {
    if (/^\s*(```|~~~)/.test(line)) fence = !fence;
    const heading = fence ? null : /^(#{1,6})\s+(.+?)\s*$/.exec(line);
    if (heading === null) {
      sections.at(-1)!.text += `${line}\n`;
      continue;
    }
    const id = idOf(heading[2]!, seen);
    if (heading[1] !== '#') sections.push({heading: words(heading[2]!), id, text: ''});
  }
  return sections.map((one) => ({...one, text: plain(one.text)})).filter((one) => one.text !== '');
}

/** `text` in parts of at most `most` letters, cut between paragraphs, then
 *  between lines, then between sentences. */
export function parts(text: string, most: number, cuts: string[] = ['\n\n', '\n', '. ']): string[] {
  if (text.length <= most) return [text];
  const [cut, ...finer] = cuts;
  if (cut === undefined) return [text.slice(0, most), ...parts(text.slice(most), most, [])];
  const out: string[] = [];
  let held = '';
  for (const piece of text.split(cut)) {
    const joined = held === '' ? piece : held + cut + piece;
    if (joined.length <= most) {
      held = joined;
      continue;
    }
    if (held !== '') out.push(held);
    const smaller = parts(piece, most, finer);
    held = smaller.pop() ?? '';
    out.push(...smaller);
  }
  return held === '' ? out : [...out, held];
}
