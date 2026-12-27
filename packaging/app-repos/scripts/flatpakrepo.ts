/* Writes the .flatpakrepo file that points Flatpak at the remote. The GPGKey
 * is the base64 of the binary key export; it is included only when signed. */

export type FlatpakRepo = {
  origin: string;
  gpgKey?: string;
};

export function flatpakRepoText(repo: FlatpakRepo): string {
  const origin = repo.origin.replace(/\/+$/, '');
  const lines = [
    '[Flatpak Repo]',
    'Title=LosOS app',
    `Url=${origin}/flatpak/repo`,
    'Comment=The LosOS app for Linux',
    `Homepage=${origin}/`,
  ];
  if (repo.gpgKey !== undefined && repo.gpgKey !== '') lines.push(`GPGKey=${repo.gpgKey}`);
  return `${lines.join('\n')}\n`;
}

if (import.meta.main) {
  const out = Bun.argv[2];
  const origin = Bun.argv[3] ?? 'https://losos.dasmat.us';
  const gpgKey = Bun.argv[4] ?? '';
  if (out === undefined) throw new Error('usage: bun flatpakrepo.ts <out> [origin] [gpg-key-base64]');
  await Bun.write(out, flatpakRepoText({ origin, gpgKey }));
}
