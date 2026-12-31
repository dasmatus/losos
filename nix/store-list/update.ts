#!/usr/bin/env bun
// Writes backend/store-core/data/services.json, the services the Store offers.
//
//   git clone --depth 1 https://github.com/awesome-selfhosted/awesome-selfhosted-data DIR
//   bun nix/store-list/update.ts DIR
//
// The names and descriptions are awesome-selfhosted's (CC BY-SA 3.0). How an
// image starts on a box is in recipes.json, written by hand and tried: the image was
// started with no capabilities, one data folder and that port, and its page
// answered. own.json holds the services whose images the box
// knows by name. Each author is the account on GitHub, GitLab or another forge
// that the source code is in. rules.json names what is left out because a LosOS app does
// that job, by the list's tags or by the service.
//
// It stops when a recipe names a service that is gone, archived or left out,
// so a list that moved on is noticed here and not on a box.

interface Listed {
  name: string;
  description: string;
  source_code_url: string;
  tags: string[];
  archived?: boolean;
}

interface Rules {
  hiddenTags: Record<string, string>;
  hiddenServices: Record<string, string>;
  categories: Record<string, string>;
  otherwise: string;
}

interface Recipe {
  image: string;
  tag?: string;
  /** For a service whose tags on the list say nothing about what it is for. */
  category?: string;
  start: Record<string, unknown>;
}

const here = import.meta.dir;
const list = Bun.argv[2];
if (list === undefined) throw new Error("usage: bun nix/store-list/update.ts AWESOME-SELFHOSTED-DATA");

const rules = (await Bun.file(`${here}/rules.json`).json()) as Rules;
const recipes = (await Bun.file(`${here}/recipes.json`).json()) as Record<string, Recipe>;
const own = (await Bun.file(`${here}/own.json`).json()) as Record<string, string>[];

/** The LosOS app that does this job already, if one does. */
function ours(slug: string, tags: readonly string[]): string | undefined {
  return rules.hiddenServices[slug] ?? tags.map((tag) => rules.hiddenTags[tag.trim()]).find((app) => app !== undefined);
}

/** A tag the list renamed would hide nothing any more, so it stops the run. */
async function known(): Promise<void> {
  const tags = new Set<string>();
  for await (const path of new Bun.Glob("software/*.yml").scan(list)) {
    const listed = Bun.YAML.parse(await Bun.file(`${list}/${path}`).text()) as Listed;
    for (const tag of listed.tags) tags.add(tag.trim());
  }
  for (const tag of [...Object.keys(rules.hiddenTags), ...Object.keys(rules.categories)]) {
    if (!tags.has(tag)) throw new Error(`rules.json names the tag ${tag}, which the list no longer has`);
  }
}

/** The account the source code is in: the first part of its address. */
function author(slug: string, source: string): string {
  const { origin, pathname } = new URL(source);
  const [account, repository] = pathname.split("/").filter((part) => part !== "");
  if (account === undefined || repository === undefined) throw new Error(`${slug} has no account in ${source}`);
  return `${origin}/${account}`;
}

async function row(slug: string, recipe: Recipe): Promise<Record<string, unknown>> {
  const file = Bun.file(`${list}/software/${slug}.yml`);
  if (!(await file.exists())) throw new Error(`${slug} is no longer on the list`);
  const listed = Bun.YAML.parse(await file.text()) as Listed;
  if (listed.archived === true) throw new Error(`${slug} is archived`);
  const app = ours(slug, listed.tags);
  if (app !== undefined) throw new Error(`${slug} does the job of ${app}`);
  const category = recipe.category ?? listed.tags.map((tag) => rules.categories[tag.trim()]).find((known) => known !== undefined);
  return {
    image: recipe.image,
    ...(recipe.tag === undefined ? {} : { tag: recipe.tag }),
    name: listed.name.trim(),
    author: author(slug, listed.source_code_url),
    summary: listed.description.trim().replace(/\[([^\]]*)\]\([^)]*\)/g, "$1").replace(/[`*]/g, ""),
    category: category ?? rules.otherwise,
    source: "awesome-selfhosted",
    start: recipe.start,
  };
}

await known();
const rows = [
  ...own.map((service) => ({ ...service, source: "LosOS" })),
  ...(await Promise.all(Object.entries(recipes).map(([slug, recipe]) => row(slug, recipe)))),
].sort((one, other) => String(one["name"]).localeCompare(String(other["name"]), "en"));
const lines = rows.map((service) => `  ${JSON.stringify(service)}`);
await Bun.write(`${here}/../../backend/store-core/data/services.json`, `[\n${lines.join(",\n")}\n]\n`);
console.log(`${rows.length} services`);
