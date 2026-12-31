import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { copyFileSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';

const NOREPLY = 'me@users.noreply.github.com';

/** Commits each set of files in a new repository and pushes them all at once. */
function push(t, commits, { email = NOREPLY, message = 'Change', words = '' } = {}) {
  const dir = mkdtempSync(join(tmpdir(), 'pre-push-'));
  t.after(() => rmSync(dir, { recursive: true }));
  const git = (...args) => spawnSync('git', ['-c', 'user.name=me', '-c', `user.email=${email}`, ...args],
    { cwd: dir, encoding: 'utf8', env: { ...process.env, GIT_CONFIG_GLOBAL: '/dev/null' } });
  git('init', '-q');
  git('init', '-q', '--bare', 'remote.git');
  git('remote', 'add', 'origin', 'remote.git');
  copyFileSync(new URL('pre-push', import.meta.url), join(dir, '.git/hooks/pre-push'));
  writeFileSync(join(dir, '.git/info/private-words'), words);
  for (const files of commits) {
    for (const [name, text] of Object.entries(files)) writeFileSync(join(dir, name), text);
    git('add', '-f', ...Object.keys(files));
    assert.equal(git('commit', '-q', '-m', message).status, 0);
  }
  const { status, stderr } = git('push', '-q', 'origin', 'HEAD:main');
  return { passed: status === 0, stderr };
}

test('ordinary work goes through', (t) => {
  const { passed, stderr } = push(t, [{ 'a.js': 'const token = settings.token;\n// npx cli@2, icon@2x.png, me@example.com\n' }]);
  assert.ok(passed, stderr);
});

// Put together here, so that this file passes its own check.
const key = 'sk-' + 'a1B2'.repeat(6);
const email = ['someone', 'mail.com'].join('@');
for (const [what, text] of Object.entries({
  'a key or token': `x = ${key}`,
  'a private key': '-----BEGIN ' + 'PRIVATE KEY-----',
  'a password or key': 'password: ' + '"hunter2hunter2"',
  'an email address': `write to ${email}`,
  'a phone, card or ID number': 'call 138' + '00138000',
  'your home folder': `open ${homedir()}/notes`,
  'one of your private words': 'by Jane Doe',
})) {
  test(`stops ${what}`, (t) => {
    const { passed, stderr } = push(t, [{ 'a.txt': `fine\n${text}\n` }], { words: 'jane doe\n' });
    assert.ok(!passed);
    assert.match(stderr, new RegExp(`a\\.txt:2 \\(\\w+\\): ${what}`));
    assert.ok(!stderr.includes(text), 'the report must not repeat the secret');
  });
}

test('stops a secret that a later commit removed', (t) => {
  assert.ok(!push(t, [{ 'a.txt': key }, { 'a.txt': 'gone' }]).passed);
});

test('stops a real email address in the commit, a secret in its message, and private files', (t) => {
  assert.ok(!push(t, [{ 'a.txt': 'fine' }], { email }).passed);
  assert.ok(!push(t, [{ 'a.txt': 'fine' }], { message: `Use ${key}` }).passed);
  assert.ok(!push(t, [{ '.env': 'A=1' }]).passed);
});

test('lets a marked false alarm through and names pictures', (t) => {
  const { passed, stderr } = push(t, [{ 'a.txt': `${key} privacy-ok`, 'b.png': '\0\0' }]);
  assert.ok(passed, stderr);
  assert.match(stderr, /b\.png/);
});
