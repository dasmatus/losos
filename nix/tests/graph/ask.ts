// Asks a GraphQL endpoint of the box from a page of it, as the person signed
// in there, for the scripts nix/tests/graph/script.nix puts beside this file.

type Answer = { data?: Record<string, any> | null; errors?: { message: string }[] };

/** What the one field of `query` answers. The page is on the box already. */
export async function ask(page, path: string, query: string, variables: object = {}): Promise<any> {
  const [status, text] = await page.evaluate(
    async ([path, body]) => {
      const r = await fetch(path, { method: "POST", headers: { "Content-Type": "application/json" }, body });
      return [r.status, await r.text()];
    },
    [path, JSON.stringify({ query, variables })],
  );
  if (status !== 200) throw new Error(`${path} answered ${status}: ${text}`);
  const { data, errors } = JSON.parse(text) as Answer;
  if (errors !== undefined || !data) throw new Error(`${path} refused ${query}: ${text}`);
  return Object.values(data)[0];
}

/** The number of `name` in LosOS Cloud's `folder`. The home folder is "". */
export async function fileId(page, folder: string, name: string): Promise<number> {
  const query = "query($path: String!) { folder(path: $path) { entries { id name } } }";
  const { entries } = await ask(page, "/cloud/api/graphql", query, { path: folder });
  const found = entries.find((e: { name: string }) => e.name === name);
  if (found === undefined) throw new Error(`${folder}/${name} is not in LosOS Cloud`);
  return found.id;
}
