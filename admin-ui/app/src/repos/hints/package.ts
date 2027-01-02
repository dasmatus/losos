import { languageServerInstall } from "@/graph/box/mason";
import { HintsFailure } from "./failure";
import { serverFor, type Language } from "./language";

/* A language server's package, from the box. The box fetches one the first
 * time somebody asks for it (backend/plugins/mason), and says how far it is
 * in index.json, which a visitor over an edge can read too. */

enum Kept {
  Folder = "/language-servers/kept",
}

enum Wait {
  Between = 1000,
  Times = 180,
}

interface Entry {
  name: string;
  state: string;
  file: string | null;
}

async function entry(name: string): Promise<Entry | undefined> {
  const answer = await fetch(`${Kept.Folder}/index.json`, { cache: "no-store" });
  if (!answer.ok) return undefined;
  const { servers } = (await answer.json()) as { servers: Entry[] };
  return servers.find((server) => server.name === name);
}

const pause = () => new Promise((done) => window.setTimeout(done, Wait.Between));

/** The name of the package, once the box has it. */
async function installed(name: string): Promise<string> {
  let found = await entry(name);
  if (found?.file != null) return found.file;
  await languageServerInstall({ name }).catch(() => {
    throw new HintsFailure("gitHints.notInstalled");
  });
  for (let tries = 0; tries < Wait.Times; tries += 1) {
    found = await entry(name);
    if (found?.file != null) return found.file;
    if (found?.state === "failed") break;
    await pause();
  }
  throw new HintsFailure("gitHints.notInstalled");
}

export async function serverPackage(language: Language): Promise<ArrayBuffer> {
  const file = await installed(serverFor(language));
  const answer = await fetch(`${Kept.Folder}/${file}`);
  if (!answer.ok) throw new HintsFailure("gitHints.notInstalled");
  return answer.arrayBuffer();
}
