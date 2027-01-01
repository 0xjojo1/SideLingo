// Runs inside DeepSeek Harness. Passes each question on to the SideLingo app, and stays quiet when that is gone.
import { spawn } from 'node:child_process';

const APP = process.platform === 'win32'
  ? `${process.env.LOCALAPPDATA}\\SideLingo\\sidelingo.exe`
  : '/Applications/SideLingo.app/Contents/MacOS/sidelingo';

export const name = 'sidelingo';

export function apply(ctx) {
  ctx.on('agent/pre-step', ({ agent, messages }, next) => {
    for (const { id, source, content } of messages) {
      if (source?.kind !== 'user') continue; // nobody typed this
      try {
        const app = spawn(APP, ['hook', 'dsh'], { stdio: ['pipe', 'ignore', 'ignore'] });
        app.on('error', () => {});
        app.stdin.on('error', () => {});
        app.stdin.end(JSON.stringify({ hook_event_name: 'UserPromptSubmit', session_id: agent.id, prompt_id: id, prompt: content }));
      } catch {}
    }
    return next();
  });
}
