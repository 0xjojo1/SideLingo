// Starts the installed app and asks one question the way each agent does. For the build machines:
// it needs an empty settings folder, so do not run it where you use SideLingo.
import assert from 'node:assert/strict';
import { spawn, spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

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
  };

  // The other agents get their hooks from the app. Empty programs stand in for them, so that it finds them.
  const home = homedir(), at = (file) => join(home, file);
  const put = (file, text) => { mkdirSync(join(at(file), '..'), { recursive: true }); writeFileSync(at(file), text); };
  for (const name of ['grok', 'copilot', 'opencode', 'dsh', 'kimi', 'qwen', 'codebuddy', 'qodercli', 'pi', 'droid', 'devin']) put(`.local/bin/${name}${windows ? '.cmd' : ''}`, '');
  put('.dsh/profiles/web/cordis.patch.yml', '[]\n');
  const connected = spawnSync(app, ['connect'], { encoding: 'utf8' }).stdout.trim().split(', ');
  for (const name of ['Grok Build', 'GitHub Copilot', 'OpenCode', 'DeepSeek Harness', 'Kimi Code', 'Qwen Code', 'CodeBuddy', 'Qoder', 'Pi', 'Factory Droid', 'Devin']) assert(connected.includes(name), `${name} is not connected, only ${connected}`);

  // Each one starts its hook in its own way.
  const json = (file) => JSON.parse(readFileSync(at(file), 'utf8'));
  const claudes = (file) => json(file).hooks.UserPromptSubmit[0].hooks[0];
  const powershell = (command) => (windows ? ['powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', command]] : shell(command));
  const gitBash = (command) => (windows ? ['C:/Program Files/Git/bin/bash.exe', ['-c', command]] : shell(command));
  const cmd = (command) => [command, [], { shell: true }];
  const noShell = ({ command, args }) => (args ? [command, args] : shell(command));
  const kimi = readFileSync(at('.kimi-code/config.toml'), 'utf8').match(/^command = (".*")$/m)[1];
  const desktop = json('.cursor/hooks.json').hooks.beforeSubmitPrompt[0].command;
  const own = {
    'Grok Build': noShell(claudes('.grok/hooks/sidelingo.json')),
    'Grok Build for the desktop': powershell(windows ? `$OutputEncoding = [Text.Encoding]::UTF8; $input | & { $input | ${desktop} }` : desktop),
    'GitHub Copilot': powershell(json('.copilot/hooks/sidelingo.json').hooks.UserPromptSubmit[0].command),
    'Kimi Code': cmd(JSON.parse(kimi)),
    'Qwen Code': noShell(claudes('.qwen/settings.json')),
    CodeBuddy: gitBash(claudes('.codebuddy/settings.json').command),
    Qoder: noShell(claudes('.qoder/settings.json')),
    'Factory Droid': cmd(json('.factory/hooks.json').UserPromptSubmit[0].hooks[0].command),
    Devin: gitBash(claudes(windows ? 'AppData/Roaming/devin/config.json' : '.config/devin/config.json').command),
  };
  for (const [agent, hook] of Object.entries(own)) asked[agent] = [hook, (n) => ({ ...typed, prompt_id: `${agent} ${n}` })];
  for (const [agent, [[command, args, options], event]] of Object.entries(asked)) {
    said = '';
    await until(`a question from ${agent} arrives`, (n) => {
      if (said.includes('ApiIncomplete')) return true; // it arrived, and no translator is set up here
      const hook = spawnSync(command, args, { ...options, input: JSON.stringify(event(n)), encoding: 'utf8' });
      assert.equal(hook.status, 0, `${agent}: ${hook.stderr}`);
      if (agent === 'Antigravity') assert.deepEqual(JSON.parse(hook.stdout), {});
      if (agent === 'Grok Build for the desktop') assert.deepEqual(JSON.parse(hook.stdout), { continue: true });
    });
  }

  // These three load a plugin of ours.
  const load = (file) => import(pathToFileURL(at(file)));
  const plugins = {
    'DeepSeek Harness': async (n) => (await load('.dsh/profiles/web/sidelingo.mjs')).apply({
      on: (_, step) => step({ agent: { id: 'smoke' }, messages: [{ id: `dsh ${n}`, source: { kind: 'user' }, content: [{ type: 'text', text: prompt }] }] }, () => {}),
    }),
    OpenCode: async (n) => (await load('.config/opencode/plugins/sidelingo/index.js')).default.setup({
      session: {
        hook: async (_, ask) => ask({ sessionID: 'smoke', messageID: `opencode ${n}`, prompt: { text: prompt } }),
        get: async () => ({}),
      },
    }),
    Pi: async () => (await load('.pi/agent/extensions/sidelingo.ts')).default({
      on: (_, ask) => ask({ text: prompt }, { sessionManager: { getSessionId: () => 'smoke' } }),
    }),
  };
  for (const [agent, ask] of Object.entries(plugins)) {
    said = '';
    await until(`a question from ${agent} arrives`, (n) => said.includes('ApiIncomplete') || void ask(n));
  }
} finally {
  running.kill();
}
