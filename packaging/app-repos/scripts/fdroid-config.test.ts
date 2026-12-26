import { expect, test } from 'bun:test';

import { fdroidConfigYaml } from './fdroid-config';

const signing = {
  keystore: '/tmp/fdroid/test.p12',
  keystorePassword: 'store pass "with quotes"',
  keyAlias: 'fdroid',
  keyPassword: 'key pass',
};

test('writes the LosOS repo config and signing settings', () => {
  const parsed = Bun.YAML.parse(fdroidConfigYaml(signing)) as Record<string, string>;
  expect(parsed.repo_url).toBe('https://losos.dasmat.us/fdroid/repo');
  expect(parsed.repo_name).toBe('LosOS app');
  expect(parsed.repo_description).toBe('The LosOS app for Android');
  expect(parsed.keystore).toBe('/tmp/fdroid/test.p12');
  expect(parsed.keystorepass).toBe('store pass "with quotes"');
  expect(parsed.repo_keyalias).toBe('fdroid');
  expect(parsed.keypass).toBe('key pass');
  expect(parsed.archive_older).toBe(0);
  expect(fdroidConfigYaml(signing)).not.toContain('Tauri');
});

test('takes the repo URL from the caller for local builds', () => {
  const parsed = Bun.YAML.parse(
    fdroidConfigYaml(signing, 'https://example.test/fdroid/repo'),
  ) as Record<string, string>;
  expect(parsed.repo_url).toBe('https://example.test/fdroid/repo');
});
