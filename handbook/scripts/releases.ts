/* The repository's releases, as GitHub's API lists them: what the AltStore
 * source and the front page's download button are both made from. */

export type Asset = { name: string; size: number; browser_download_url: string };
export type Release = {
  tag_name: string;
  draft: boolean;
  published_at: string | null;
  body: string | null;
  assets: Asset[];
};

/** Every release there is. `token` is optional and raises GitHub's rate limit. */
export async function releases(repo: string, token: string | undefined): Promise<Release[]> {
  const all: Release[] = [];
  for (let page = 1; ; page++) {
    const response = await fetch(`https://api.github.com/repos/${repo}/releases?per_page=100&page=${page}`, {
      headers: {
        accept: 'application/vnd.github+json',
        'x-github-api-version': '2022-11-28',
        ...(token ? { authorization: `Bearer ${token}` } : {}),
      },
    });
    if (!response.ok) throw new Error(`GitHub answered ${response.status} for the release list`);
    const batch = (await response.json()) as Release[];
    all.push(...batch);
    if (batch.length < 100) return all;
  }
}
