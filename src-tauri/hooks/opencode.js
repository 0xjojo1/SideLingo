// Runs inside OpenCode. Passes each question on to the SideLingo app, and stays quiet when that is gone.
import { spawn } from 'node:child_process';

function send(question) {
  try {
    const app = spawn('/Applications/SideLingo.app/Contents/MacOS/sidelingo', ['hook', 'opencode'], { stdio: ['pipe', 'ignore', 'ignore'] });
    app.on('error', () => {});
    app.stdin.on('error', () => {});
    app.stdin.end(JSON.stringify({ hook_event_name: 'UserPromptSubmit', ...question }));
  } catch {}
}

export default {
  id: 'sidelingo',
  async setup(ctx) {
    await ctx.session.hook('prompt', ({ sessionID, messageID, prompt }) => {
      const question = { session_id: sessionID, prompt_id: messageID, prompt: prompt.text };
      // A session with a parent belongs to a subagent, so nobody typed this.
      ctx.session.get({ sessionID }).then((session) => session.parentID || send(question), () => {});
    });
  },
};
