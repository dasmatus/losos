/* `bun run test:browser`: every *.unit and *.browser file in tests/, in
 * name order, one Bun process each. A new test file joins by being here;
 * tests/not-in-suite.txt names the files left out and why. A failed file
 * does not stop the rest: the failures are listed at the end. */

import { Glob } from 'bun';

enum Pattern {
  Tests = '*.{unit,browser}.{ts,mjs}',
}

class Suite {
  static async skipped(): Promise<Set<string>> {
    const text = await Bun.file(`${import.meta.dir}/not-in-suite.txt`).text();
    const names = text.split('\n').map((line) => line.replace(/#.*/, '').trim());
    return new Set(names.filter((name) => name !== ''));
  }

  static async files(): Promise<string[]> {
    const skipped = await Suite.skipped();
    const found = await Array.fromAsync(new Glob(Pattern.Tests).scan({ cwd: import.meta.dir }));
    const missing = [...skipped].filter((name) => !found.includes(name));
    if (missing.length > 0) throw new Error(`not-in-suite.txt names files that do not exist: ${missing.join(', ')}`);
    return found.filter((name) => !skipped.has(name)).sort();
  }

  static async run(file: string): Promise<boolean> {
    console.log(`── tests/${file}`);
    const child = Bun.spawn(['bun', `tests/${file}`], { cwd: `${import.meta.dir}/..`, stdout: 'inherit', stderr: 'inherit' });
    return (await child.exited) === 0;
  }

  static async main(): Promise<void> {
    const files = await Suite.files();
    const failed: string[] = [];
    for (const file of files) {
      if (!(await Suite.run(file))) failed.push(file);
    }
    if (failed.length > 0) {
      const names = failed.map((name) => `  tests/${name}`).join('\n');
      throw new Error(`${failed.length} of ${files.length} test files failed:\n${names}`);
    }
    console.log(`all ${files.length} test files passed`);
  }
}

await Suite.main();
