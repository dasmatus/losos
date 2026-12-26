/* Publishes the repo directories produced by the build jobs to the orphan
 * branch app-repos. A job that skipped its repo leaves the previous directory
 * untouched, and commits are pushed normally without rewriting history. */

type Status = { produced?: boolean };

enum Branch {
  Name = 'app-repos',
}

type Result = { code: number; stdout: string; stderr: string };

function run(args: string[], allowFailure = false): Result {
  const result = Bun.spawnSync(args, { stdout: 'pipe', stderr: 'pipe' });
  const resultOut = {
    code: result.exitCode,
    stdout: new TextDecoder().decode(result.stdout),
    stderr: new TextDecoder().decode(result.stderr),
  };
  if (!allowFailure && resultOut.code !== 0) {
    throw new Error(`${args.join(' ')} failed (${resultOut.code}): ${resultOut.stderr.trim()}`);
  }
  return resultOut;
}

function git(args: string[], allowFailure = false): Result {
  return run(['git', ...args], allowFailure);
}

async function recordOutput(key: string, value: string): Promise<void> {
  const path = Bun.env.GITHUB_OUTPUT;
  if (path === undefined || path === '') return;
  const file = Bun.file(path);
  const existing = (await file.exists()) ? await file.text() : '';
  const prefix = existing === '' || existing.endsWith('\n') ? existing : `${existing}\n`;
  await Bun.write(path, `${prefix}${key}=${value}\n`);
}

async function switchToBranch(): Promise<void> {
  const remote = git(['ls-remote', '--exit-code', '--heads', 'origin', Branch.Name], true);
  if (remote.code === 0 && remote.stdout.trim() !== '') {
    git(['fetch', '--depth=1', 'origin', `${Branch.Name}:refs/remotes/origin/${Branch.Name}`]);
    git(['checkout', '-B', Branch.Name, `origin/${Branch.Name}`]);
  } else {
    git(['checkout', '--orphan', Branch.Name]);
    git(['rm', '-rf', '--ignore-unmatch', '.']);
  }
}

async function replaceProduced(incoming: string, dir: string): Promise<void> {
  const statusPath = `${incoming}/${dir}/status.json`;
  const statusFile = Bun.file(statusPath);
  if (!(await statusFile.exists())) throw new Error(`missing ${statusPath}`);
  const status = (await statusFile.json()) as Status;
  if (status.produced !== true) {
    console.log(`${dir}: not produced by this run; keeping the previous branch content`);
    return;
  }
  const source = `${incoming}/${dir}/${dir}`;
  if (run(['test', '-d', source], true).code !== 0) {
    throw new Error(`missing produced directory ${source}`);
  }
  run(['rm', '-rf', '--', dir]);
  run(['cp', '-a', '--', source, dir]);
  console.log(`${dir}: replaced from ${source}`);
}

async function main(): Promise<void> {
  const incoming = Bun.argv[2] ?? `${Bun.env.RUNNER_TEMP ?? '/tmp'}/incoming`;
  git(['config', 'user.name', 'github-actions[bot]']);
  git(['config', 'user.email', '41898282+github-actions[bot]@users.noreply.github.com']);
  await switchToBranch();
  for (const dir of ['flatpak', 'fdroid', 'altstore']) {
    await replaceProduced(incoming, dir);
  }
  git(['add', '-A']);
  const staged = git(['diff', '--cached', '--quiet'], true);
  if (staged.code === 0) {
    console.log('::notice::the app repos are unchanged; no commit or push');
    await recordOutput('changed', 'false');
    return;
  }
  if (staged.code !== 1) throw new Error(`git diff failed (${staged.code}): ${staged.stderr.trim()}`);
  git(['commit', '-m', 'chore(app-repos): publish the LosOS app repos']);
  git(['push', 'origin', `HEAD:refs/heads/${Branch.Name}`]);
  console.log(`pushed ${Branch.Name}`);
  await recordOutput('changed', 'true');
}

await main();
