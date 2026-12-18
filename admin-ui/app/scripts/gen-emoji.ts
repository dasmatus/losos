/* Writes the emoji picker's data, src/emoji/data/, from Unicode's own
 * files: emoji-test.txt for the emoji, their order, groups and skin tones,
 * and CLDR's annotations for each emoji's name and search words in
 * English, Slovak and German. Both are under the Unicode licence
 * (src/emoji/data/LICENSE.md). Run it again only to move to a newer
 * Unicode release: `bun scripts/gen-emoji.ts`. Emoji newer than 15.1 are
 * left out, because older phones and the box's own font draw them as
 * boxes. */

enum Source {
  EmojiTest = "https://unicode.org/Public/emoji/16.0/emoji-test.txt",
  Cldr = "https://raw.githubusercontent.com/unicode-org/cldr-json/48.0.0/cldr-json",
}

enum Tone {
  Light = "light skin tone",
  MediumLight = "medium-light skin tone",
  Medium = "medium skin tone",
  MediumDark = "medium-dark skin tone",
  Dark = "dark skin tone",
}

interface Entry {
  emoji: string;
  name: string;
  group: number;
  tones: string[];
}

type Annotations = Record<string, { default?: string[]; tts?: string[] }>;

async function fetchText(url: string): Promise<string> {
  const response = await fetch(url);
  if (!response.ok) throw new Error(`${url}: ${response.status}`);
  return response.text();
}

/** The emoji people pick from, in Unicode's order, each tone on its base. */
function readEmojiTest(text: string): { groups: string[]; entries: Entry[] } {
  const groups: string[] = [];
  const entries: Entry[] = [];
  const byName = new Map<string, Entry>();
  const tones: string[] = Object.values(Tone);
  for (const line of text.split("\n")) {
    if (line.startsWith("# group: ")) {
      groups.push(line.slice(9).trim());
      continue;
    }
    const match = /^[0-9A-F ]+; fully-qualified\s+# (\S+) E(\d+)\.(\d+) (.+)$/u.exec(line);
    if (match === null) continue;
    const [, emoji = "", major = "0", minor = "0", name = ""] = match;
    if (Number(major) * 10 + Number(minor) > 151) continue;
    if (groups.at(-1) === "Component") continue;
    const group = groups.filter((g) => g !== "Component").length - 1;
    const colon = name.indexOf(": ");
    const tone = colon < 0 ? -1 : tones.indexOf(name.slice(colon + 2));
    const base = tone < 0 ? undefined : byName.get(name.slice(0, colon));
    if (base !== undefined) {
      base.tones[tone] = emoji;
      continue;
    }
    if (colon >= 0 && name.includes("skin tone")) continue;
    const entry: Entry = { emoji, name, group, tones: [] };
    byName.set(name, entry);
    entries.push(entry);
  }
  return { groups: groups.filter((g) => g !== "Component"), entries };
}

async function readAnnotations(locale: string): Promise<Annotations> {
  const plain = JSON.parse(await fetchText(`${Source.Cldr}/cldr-annotations-full/annotations/${locale}/annotations.json`));
  const derived = JSON.parse(await fetchText(`${Source.Cldr}/cldr-annotations-derived-full/annotationsDerived/${locale}/annotations.json`));
  return { ...derived.annotationsDerived.annotations, ...plain.annotations.annotations };
}

/** One line per emoji: its name, a tab, then its search words. */
function wordsFor(entry: Entry, annotations: Annotations): string {
  const found = annotations[entry.emoji] ?? annotations[entry.emoji.replaceAll("️", "")];
  const name = found?.tts?.[0] ?? entry.name;
  const words = (found?.default ?? []).filter((word) => word !== name);
  return [name, words.join("|")].join("\t");
}

async function main(): Promise<void> {
  const out = `${import.meta.dir}/../src/emoji/data`;
  const { groups, entries } = readEmojiTest(await fetchText(Source.EmojiTest));
  const list = entries.map((e) => (e.tones.length === 5 ? [e.emoji, e.group, e.tones] : [e.emoji, e.group]));
  await Bun.write(`${out}/emoji.json`, `${JSON.stringify({ groups: groups.length, list })}\n`);
  for (const locale of ["en", "sk", "de"]) {
    const annotations = await readAnnotations(locale);
    await Bun.write(`${out}/${locale}.json`, `${JSON.stringify(entries.map((e) => wordsFor(e, annotations)))}\n`);
  }
  console.log(`${entries.length} emoji in ${groups.length} groups`);
}

await main();
