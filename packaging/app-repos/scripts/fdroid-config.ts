/* Writes fdroidserver's config.yml from the signing secrets held in the job's
 * environment. The file is created under umask 077 in the job's temporary
 * work directory and never reaches an artifact. */

export type FdroidSigning = {
  keystore: string;
  keystorePassword: string;
  keyAlias: string;
  keyPassword: string;
};

export function fdroidConfigYaml(
  signing: FdroidSigning,
  repoUrl = 'https://losos.dasmat.us/fdroid/repo',
): string {
  const quote = (value: string) => JSON.stringify(value);
  return [
    `repo_url: ${quote(repoUrl)}`,
    `repo_name: ${quote('LosOS app')}`,
    `repo_description: ${quote('The LosOS app for Android')}`,
    'archive_older: 0',
    `keystore: ${quote(signing.keystore)}`,
    `keystorepass: ${quote(signing.keystorePassword)}`,
    `repo_keyalias: ${quote(signing.keyAlias)}`,
    `keypass: ${quote(signing.keyPassword)}`,
    '',
  ].join('\n');
}

function envSigning(): FdroidSigning {
  return {
    keystore: Bun.env.FDROID_KEYSTORE_PATH ?? '',
    keystorePassword: Bun.env.FDROID_KEYSTORE_PASSWORD ?? '',
    keyAlias: Bun.env.FDROID_KEY_ALIAS ?? '',
    keyPassword: Bun.env.FDROID_KEY_PASSWORD ?? '',
  };
}

if (import.meta.main) {
  const out = Bun.argv[2];
  if (out === undefined) throw new Error('usage: bun fdroid-config.ts <config.yml>');
  await Bun.write(out, fdroidConfigYaml(envSigning(), Bun.env.FDROID_REPO_URL || undefined));
}
