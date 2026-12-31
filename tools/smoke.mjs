// Starts the installed app and asks one question the way each agent does. For the build machines:
// it needs an empty settings folder, so do not run it where you use SideLingo.
import assert from 'node:assert/strict';
import { spawn, spawnSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';

const windows = process.platform === 'win32';
const { APPDATA, LOCALAPPDATA } = process.env;
const [installed, bundled, data] = windows
  ? [join(LOCALAPPDATA, 'SideLingo/sidelingo.exe'), join(LOCALAPPDATA, 'SideLingo/agents'), join(APPDATA, 'SideLingo')]
  : ['/Applications/SideLingo.app/Contents/MacOS/sidelingo', '/Applications/SideLingo.app/Contents/Resources/agents', join(homedir(), 'Library/Application Support/SideLingo')];
const [, , app = installed, agents = bundled] = process.argv;

async function until(what, check) {
  for (let i = 0; i < 60; i++) {
    if (check(i)) return console.log(`ok: ${what}`);
    await new Promise((resolve) => setTimeout(resolve, 500));
  }
  throw new Error(`Waited 30 seconds: ${what}. The app said: ${said || 'nothing'}`);
}

let said = '';
const running = spawn(app, { stdio: ['ignore', 'ignore', 'pipe'] });
running.stderr.on('data', (text) => { said += text; });

try {
  const settings = join(data, 'settings.json');
  await until('the page loads and fills in the language', () => existsSync(settings) && JSON.parse(readFileSync(settings, 'utf8')).native);

  const read = (file) => JSON.parse(readFileSync(join(agents, 'plugin', file), 'utf8'));
  const both = read('hooks/hooks.json').hooks.UserPromptSubmit[0].hooks[0];
  const shell = (command) => (windows ? ['cmd.exe', ['/C', command]] : ['/bin/sh', ['-c', command]]);
  const prompt = 'Why is this page so slow to load?';
  const typed = { hook_event_name: 'UserPromptSubmit', session_id: 'smoke', prompt };
  // Each try has its own number, because the app ignores a question it has seen.
  const asked = {
    'Claude Code': [both.args ? [both.command, both.args] : shell(both.command), (n) => ({ ...typed, prompt_id: `claude ${n}` })],
    Codex: [shell(windows ? both.commandWindows : both.command), (n) => ({ ...typed, turn_id: `codex ${n}` })],
    Antigravity: [shell(read('hooks.json').sidelingo.PreInvocation[0].command), (n) => ({ hookEventName: 'PreInvocation', lastUserInput: prompt, conversationId: `agy ${n}` })],
    // The agents we give a hook of their own say who they are.
    'Kimi Code': [[app, ['hook', 'kimi']], () => ({ ...typed, prompt: [{ type: 'text', text: prompt }] })],
  };
  for (const [agent, [[command, args], event]] of Object.entries(asked)) {
    said = '';
    await until(`a question from ${agent} arrives`, (n) => {
      if (said.includes('ApiIncomplete')) return true; // it arrived, and no translator is set up here
      const hook = spawnSync(command, args, { input: JSON.stringify(event(n)), encoding: 'utf8' });
      assert.equal(hook.status, 0, `${agent}: ${hook.stderr}`);
      if (agent === 'Antigravity') assert.deepEqual(JSON.parse(hook.stdout), {});
    });
  }
} finally {
  running.kill();
}
