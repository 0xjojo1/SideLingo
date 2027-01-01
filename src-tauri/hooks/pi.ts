// Runs inside Pi. Passes each question on to the SideLingo app, and stays quiet when that is gone.
import { spawn } from 'node:child_process';

const APP = process.platform === 'win32'
  ? `${process.env.LOCALAPPDATA}\\SideLingo\\sidelingo.exe`
  : '/Applications/SideLingo.app/Contents/MacOS/sidelingo';

export default function (pi: any) {
  pi.on('input', (event: any, ctx: any) => {
    if (event.source === 'extension') return; // nobody typed this
    try {
      const app = spawn(APP, ['hook', 'pi'], { stdio: ['pipe', 'ignore', 'ignore'] });
      app.on('error', () => {});
      app.stdin.on('error', () => {});
      app.stdin.end(JSON.stringify({ hook_event_name: 'UserPromptSubmit', session_id: ctx.sessionManager.getSessionId(), prompt: event.text }));
    } catch {}
  });
}
