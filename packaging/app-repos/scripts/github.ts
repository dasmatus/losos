/* Reads the published releases of the repository through the GitHub API. */

import type { Release } from './releases';

export async function fetchAllReleases(repo: string, token: string | undefined): Promise<Release[]> {
  const all: Release[] = [];
  const api = Bun.env.GITHUB_API_URL ?? 'https://api.github.com';
  for (let page = 1; ; page += 1) {
    const response = await fetch(`${api}/repos/${repo}/releases?per_page=100&page=${page}`, {
      headers: {
        accept: 'application/vnd.github+json',
        'x-github-api-version': '2022-11-28',
        ...(token === undefined || token === '' ? {} : { authorization: `Bearer ${token}` }),
      },
    });
    if (!response.ok) throw new Error(`GitHub answered ${response.status} for the release list`);
    const batch = (await response.json()) as Release[];
    all.push(...batch);
    if (batch.length < 100) return all;
  }
}

export function githubToken(): string | undefined {
  return Bun.env.GH_TOKEN || Bun.env.GITHUB_TOKEN || undefined;
}

export function repository(): string {
  return Bun.env.GITHUB_REPOSITORY || 'dasmatus/losos';
}
