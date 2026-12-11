const CLOSING_KEYWORDS = [
  "close",
  "closes",
  "closed",
  "fix",
  "fixes",
  "fixed",
  "resolve",
  "resolves",
  "resolved",
] as const;

const KEYWORD_PATTERN = [...CLOSING_KEYWORDS].sort((a, b) => b.length - a.length).join("|");
const NUMBER_PATTERN = "[1-9][0-9]*";
const REPO_PATTERN = "[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+";
const SENTINEL = "\x00";

const PR_BODY_MARKER_RE = /<!-- losos-pr-issue-link: issue #([1-9][0-9]*) -->/;

const EMPTY_CLOSING_RE = /^Closes #[ \t]*(?=\r?\n|$)/gm;

type FenceState = {
  readonly marker: "`" | "~";
  readonly length: number;
};

declare global {
  interface ImportMeta {
    readonly main: boolean;
  }
}

export function issueBodyMarker(prNumber: number): string {
  return `<!-- losos-pr-issue-link: pr #${prNumber} -->`;
}

export function prBodyMarker(issueNumber: number): string {
  return `<!-- losos-pr-issue-link: issue #${issueNumber} -->`;
}

export function hasIssueBodyMarker(issueBody: string, prNumber: number): boolean {
  return issueBody.includes(issueBodyMarker(prNumber));
}

export function findPrBodyMarker(prBody: string): number | null {
  const match = prBody.match(PR_BODY_MARKER_RE);
  if (match === null) return null;
  const number = Number(match[1]);
  return Number.isInteger(number) && number > 0 ? number : null;
}

export function renderIssueBody(prNumber: number, repo: string): string {
  const url = `https://github.com/${repo}/pull/${prNumber}`;
  return `Tracks pull request #${prNumber}.\n\n${url}\n\n${issueBodyMarker(prNumber)}`;
}

function escapeRegExp(text: string): string {
  return text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

function readFenceOpen(line: string): FenceState | null {
  const match = line.match(/^ {0,3}(`{3,}|~{3,})/);
  if (match === null) return null;
  const run = match[1] ?? "";
  if (run === "") return null;
  const marker = run[0];
  if (marker !== "`" && marker !== "~") return null;
  return { marker, length: run.length };
}

function isFenceClose(line: string, fence: FenceState): boolean {
  const re = new RegExp(`^ {0,3}${escapeRegExp(fence.marker)}{${fence.length},}\\s*$`);
  return re.test(line);
}

function stripFencedCodeBlocks(text: string): string {
  const lines = text.split("\n");
  const out: string[] = [];
  let fence: FenceState | null = null;
  for (const line of lines) {
    if (fence === null) {
      const opened = readFenceOpen(line);
      if (opened === null) {
        out.push(line);
      } else {
        fence = opened;
        out.push(SENTINEL);
      }
      continue;
    }
    if (isFenceClose(line, fence)) fence = null;
    out.push("");
  }
  return out.join("\n");
}

function stripInlineCode(text: string): string {
  let out = "";
  let i = 0;
  while (i < text.length) {
    if (text[i] !== "`") {
      out += text[i];
      i += 1;
      continue;
    }
    let runLength = 1;
    while (text[i + runLength] === "`") runLength += 1;
    const marker = "`".repeat(runLength);
    const close = findClosingBacktickRun(text, i + runLength, runLength);
    if (close === -1) {
      out += marker;
      i += runLength;
      continue;
    }
    out += SENTINEL;
    i = close + runLength;
  }
  return out;
}

function findClosingBacktickRun(text: string, from: number, runLength: number): number {
  let i = from;
  while (i < text.length) {
    if (text[i] !== "`") {
      i += 1;
      continue;
    }
    let run = 1;
    while (text[i + run] === "`") run += 1;
    if (run === runLength) return i;
    i += run;
  }
  return -1;
}

export function stripCodeSegments(text: string): string {
  return stripInlineCode(stripFencedCodeBlocks(text));
}

function closingReferenceRegex(): RegExp {
  return new RegExp(
    `(?<![A-Za-z0-9_])(?:${KEYWORD_PATTERN})(?![A-Za-z0-9_])` +
      `\\s*:?\\s*` +
      `(?:` +
      `#(?<shortNumber>${NUMBER_PATTERN})(?![A-Za-z0-9_])(?!\\.[0-9])` +
      `|(?<repoName>${REPO_PATTERN})#(?<repoNumber>${NUMBER_PATTERN})(?![A-Za-z0-9_])(?!\\.[0-9])` +
      `|https://github\\.com/(?<urlRepoName>${REPO_PATTERN})/issues/(?<urlNumber>${NUMBER_PATTERN})(?![A-Za-z0-9_])(?!\\.[0-9])` +
      `)`,
    "gi",
  );
}

function sameRepo(left: string | undefined, right: string): boolean {
  return (left ?? "").toLowerCase() === right.toLowerCase();
}

export function hasClosingReference(body: string, repo: string): boolean {
  const scan = stripCodeSegments(body);
  for (const match of scan.matchAll(closingReferenceRegex())) {
    const groups = match.groups ?? {};
    if (groups.shortNumber !== undefined) return true;
    if (groups.repoNumber !== undefined && sameRepo(groups.repoName, repo)) return true;
    if (groups.urlNumber !== undefined && sameRepo(groups.urlRepoName, repo)) return true;
  }
  return false;
}

function isInFencedCode(text: string, index: number): boolean {
  const before = text.slice(0, index);
  const lines = before.split(/\r\n|\n|\r/);
  let fence: FenceState | null = null;
  const completed = lines.length - 1;
  for (let i = 0; i < completed; i += 1) {
    const line = lines[i] ?? "";
    if (fence === null) {
      fence = readFenceOpen(line);
    } else if (isFenceClose(line, fence)) {
      fence = null;
    }
  }
  return fence !== null;
}

export function addClosingReference(body: string, issueNumber: number): string {
  const replacement = `Closes #${issueNumber}`;
  for (const match of body.matchAll(EMPTY_CLOSING_RE)) {
    const index = match.index;
    if (index === undefined) continue;
    if (isInFencedCode(body, index)) continue;
    return body.slice(0, index) + replacement + body.slice(index + match[0].length);
  }
  return `${body}\n\nCloses #${issueNumber}`;
}

type PullRequestInfo = {
  readonly number: number;
  readonly title: string;
  readonly body: string;
  readonly state: string;
  readonly merged: boolean;
  readonly draft: boolean;
};

function record(value: unknown): Record<string, unknown> {
  if (typeof value !== "object" || value === null) throw new Error("expected an object from GitHub");
  return value as Record<string, unknown>;
}

function stringField(source: Record<string, unknown>, key: string, fallback = ""): string {
  const value = source[key];
  return typeof value === "string" ? value : fallback;
}

function boolField(source: Record<string, unknown>, key: string): boolean {
  return source[key] === true;
}

function toPullRequest(json: unknown): PullRequestInfo {
  const source = record(json);
  const number = source.number;
  if (typeof number !== "number" || !Number.isInteger(number)) throw new Error("pull request has no number");
  return {
    number,
    title: stringField(source, "title"),
    body: typeof source.body === "string" ? source.body : "",
    state: stringField(source, "state"),
    merged: boolField(source, "merged"),
    draft: boolField(source, "draft"),
  };
}

function env(name: string): string {
  const value = process.env[name];
  if (value === undefined || value === "") throw new Error(`${name} is required`);
  return value;
}

function splitRepo(repo: string): { owner: string; name: string } {
  if (!/^[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+$/.test(repo)) throw new Error(`REPO is not owner/name: ${repo}`);
  const [owner, name] = repo.split("/");
  if (owner === undefined || name === undefined || owner === "" || name === "") {
    throw new Error(`REPO is not owner/name: ${repo}`);
  }
  return { owner, name };
}

function githubHeaders(token: string, json = false): Record<string, string> {
  return {
    Accept: "application/vnd.github+json",
    Authorization: `Bearer ${token}`,
    "User-Agent": "losos-pr-issue-link",
    "X-GitHub-Api-Version": "2022-11-28",
    ...(json ? { "Content-Type": "application/json" } : {}),
  };
}

function apiMessage(json: unknown, text: string): string {
  if (typeof json === "object" && json !== null && "message" in json) {
    const message = (json as { message?: unknown }).message;
    if (typeof message === "string" && message !== "") return message;
  }
  return text === "" ? "no response body" : text.slice(0, 500);
}

async function request(
  token: string,
  path: string,
  method = "GET",
  body?: unknown,
): Promise<{ status: number; json: unknown; text: string }> {
  const response = await fetch(`https://api.github.com${path}`, {
    method,
    headers: githubHeaders(token, body !== undefined),
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  const text = await response.text();
  let json: unknown = null;
  if (text !== "") {
    try {
      json = JSON.parse(text);
    } catch {
      json = text;
    }
  }
  return { status: response.status, json, text };
}

async function requestJson(token: string, path: string, method = "GET", body?: unknown): Promise<unknown> {
  const response = await request(token, path, method, body);
  if (response.status < 200 || response.status >= 300) {
    throw new Error(`GitHub ${response.status} ${method} ${path}: ${apiMessage(response.json, response.text)}`);
  }
  return response.json;
}

async function requestOk(token: string, path: string, method = "GET", body?: unknown): Promise<void> {
  const response = await request(token, path, method, body);
  if (response.status < 200 || response.status >= 300) {
    throw new Error(`GitHub ${response.status} ${method} ${path}: ${apiMessage(response.json, response.text)}`);
  }
}

function nextLink(header: string | null): string | null {
  if (header === null) return null;
  for (const part of header.split(",")) {
    const match = part.match(/<([^>]+)>;\s*rel="next"/);
    const url = match?.[1];
    if (url !== undefined) return url;
  }
  return null;
}

async function pages(token: string, path: string): Promise<unknown[]> {
  const out: unknown[] = [];
  let url: string | null = `https://api.github.com${path}${path.includes("?") ? "&" : "?"}per_page=100`;
  let count = 0;
  while (url !== null && count < 50) {
    count += 1;
    const response = await fetch(url, { headers: githubHeaders(token) });
    const text = await response.text();
    let json: unknown = null;
    if (text !== "") {
      try {
        json = JSON.parse(text);
      } catch {
        json = text;
      }
    }
    if (response.status < 200 || response.status >= 300 || !Array.isArray(json)) {
      throw new Error(`GitHub ${response.status} ${path}: ${apiMessage(json, text)}`);
    }
    out.push(...json);
    url = nextLink(response.headers.get("link"));
  }
  if (url !== null) console.log(`::warning::stopped after 50 pages of ${path}`);
  return out;
}

async function getPullRequest(token: string, repo: string, prNumber: number): Promise<PullRequestInfo> {
  return toPullRequest(await requestJson(token, `/repos/${repo}/pulls/${prNumber}`));
}

async function hasClosingIssuesReferences(token: string, repo: string, prNumber: number): Promise<boolean> {
  const { owner, name } = splitRepo(repo);
  const query = `query PullRequestClosingReferences($owner: String!, $name: String!, $number: Int!) {
    repository(owner: $owner, name: $name) {
      pullRequest(number: $number) {
        closingIssuesReferences(first: 1) { totalCount }
      }
    }
  }`;
  const response = await request(token, "/graphql", "POST", {
    query,
    variables: { owner, name, number: prNumber },
  });
  if (response.status < 200 || response.status >= 300) {
    throw new Error(`GitHub ${response.status} POST /graphql: ${apiMessage(response.json, response.text)}`);
  }
  const payload = record(response.json);
  if (Array.isArray(payload.errors) && payload.errors.length > 0) {
    throw new Error(`GitHub GraphQL: ${JSON.stringify(payload.errors).slice(0, 500)}`);
  }
  const data = payload.data;
  if (typeof data !== "object" || data === null) return false;
  const repository = (data as Record<string, unknown>).repository;
  if (typeof repository !== "object" || repository === null) return false;
  const pullRequest = (repository as Record<string, unknown>).pullRequest;
  if (typeof pullRequest !== "object" || pullRequest === null) return false;
  const references = (pullRequest as Record<string, unknown>).closingIssuesReferences;
  if (typeof references !== "object" || references === null) return false;
  const totalCount = (references as Record<string, unknown>).totalCount;
  if (typeof totalCount === "number" && totalCount > 0) return true;
  const nodes = (references as Record<string, unknown>).nodes;
  return Array.isArray(nodes) && nodes.length > 0;
}

async function findCreatedIssue(token: string, repo: string, prNumber: number, prBody: string): Promise<number | null> {
  const recorded = findPrBodyMarker(prBody);
  if (recorded !== null) return recorded;

  for (const raw of await pages(token, `/repos/${repo}/issues?state=all&sort=created&direction=desc`)) {
    if (typeof raw !== "object" || raw === null) continue;
    const entry = raw as Record<string, unknown>;
    if ("pull_request" in entry) continue;
    const number = entry.number;
    const body = typeof entry.body === "string" ? entry.body : "";
    if (typeof number !== "number" || !Number.isInteger(number)) continue;
    if (hasIssueBodyMarker(body, prNumber)) return number;
  }
  return null;
}

async function createIssue(token: string, repo: string, prNumber: number, title: string): Promise<number> {
  const created = record(
    await requestJson(token, `/repos/${repo}/issues`, "POST", {
      title,
      body: renderIssueBody(prNumber, repo),
    }),
  );
  const number = created.number;
  if (typeof number !== "number" || !Number.isInteger(number)) throw new Error("created issue has no number");
  return number;
}

async function updatePullRequestBody(token: string, repo: string, prNumber: number, body: string): Promise<void> {
  try {
    await requestOk(token, `/repos/${repo}/pulls/${prNumber}`, "PATCH", { body });
  } catch (error) {
    const detail = error instanceof Error ? error.message : String(error);
    throw new Error(`cannot edit pull request body for pull request #${prNumber}: ${detail}`);
  }
}

function notice(message: string): void {
  console.log(`::notice::${message}`);
}

async function main(): Promise<void> {
  const token = env("GH_TOKEN");
  const repo = process.env.REPO ?? process.env.GITHUB_REPOSITORY ?? "";
  if (repo === "") throw new Error("REPO is required");
  splitRepo(repo);

  const rawPrNumber = env("PR_NUMBER");
  const prNumber = Number(rawPrNumber);
  if (!Number.isInteger(prNumber) || prNumber < 1) throw new Error("PR_NUMBER must be a positive integer");

  const pr = await getPullRequest(token, repo, prNumber);
  if (pr.state !== "open" || pr.merged) {
    notice(`pull request #${prNumber} is closed or merged; nothing to do`);
    return;
  }

  if (hasClosingReference(pr.body, repo)) {
    console.log(`pull request #${prNumber} already has a closing reference to an issue; nothing to do`);
    return;
  }
  if (await hasClosingIssuesReferences(token, repo, prNumber)) {
    console.log(`pull request #${prNumber} already closes an issue; nothing to do`);
    return;
  }

  let issueNumber = await findCreatedIssue(token, repo, prNumber, pr.body);
  if (issueNumber === null) {
    issueNumber = await createIssue(token, repo, prNumber, pr.title);
    console.log(`created issue #${issueNumber} for pull request #${prNumber}`);
  } else {
    console.log(`reusing issue #${issueNumber} for pull request #${prNumber}`);
  }

  const fresh = await getPullRequest(token, repo, prNumber);
  if (fresh.state !== "open" || fresh.merged) {
    notice(`pull request #${prNumber} was closed or merged; leaving its body unchanged`);
    return;
  }
  if (hasClosingReference(fresh.body, repo)) {
    console.log(`pull request #${prNumber} already has a closing reference to an issue; leaving body unchanged`);
    return;
  }

  const nextBody = addClosingReference(fresh.body, issueNumber);
  await updatePullRequestBody(token, repo, prNumber, nextBody);
  console.log(`added Closes #${issueNumber} to pull request #${prNumber}`);
}

if (import.meta.main) {
  void main().catch((error: unknown) => {
    console.error(`pr-issue-link: ${error instanceof Error ? error.message : String(error)}`);
    process.exit(1);
  });
}
