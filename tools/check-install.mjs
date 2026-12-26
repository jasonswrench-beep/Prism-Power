// Installs a finished setup on Windows, opens a saved plan in the installed app, reads the answer off its screen, and
// uninstalls it again:
//
//     node tools/check-install.mjs <setup.exe> [picture.png]
//
// It is for the build machine: it replaces any Prism Power already installed for the current user.

import { spawn, spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, readdirSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const [setup, picture] = process.argv.slice(2);
const folder = join(process.env.LOCALAPPDATA, 'Prism Power');
const program = join(folder, 'prism-power-app.exe');
const startMenu = join(process.env.APPDATA, 'Microsoft/Windows/Start Menu/Programs/PrismOpenResearch/Prism Power.lnk');
const wait = (ms) => new Promise((done) => setTimeout(done, ms));
const must = (ok, what) => {
  if (!ok) throw new Error(what);
  console.log(`ok: ${what}`);
};

const until = async (what, look, tries = 60) => {
  for (let i = 0; i < tries; i++) {
    const got = await Promise.resolve().then(look).catch(() => undefined);
    if (got) return must(true, what) ?? got;
    await wait(500);
  }
  throw new Error(`waited too long: ${what}`);
};

must(spawnSync(setup, ['/S'], { stdio: 'inherit' }).status === 0, 'the setup finishes');
console.log(readdirSync(folder).join('\n'));
must(existsSync(program), 'the program is installed');
must(existsSync(join(folder, 'third-party-notices.txt')), 'the license notices are beside it');
must(existsSync(startMenu), 'the Start menu has it');
const opens = spawnSync('reg', ['query', 'HKCU\\Software\\Classes\\.prismpower', '/ve'], { encoding: 'utf8' });
must(opens.stdout.includes('Prism Power file'), 'saved plans open in it');

const plan = { test: 't_independent', mode: 'a_priori', tails: 2, curve: 'size', typed: { 't_independent.effect': '.5' }, source: 'smallest', citation: '', cautious: '' };
const saved = join(mkdtempSync(join(tmpdir(), 'prism-')), 'A plan é.prismpower');
writeFileSync(saved, JSON.stringify({ app: 'Prism Power', format: 1, plan, batch: [] }));
// The debugging port lets this script read the window. The app never opens one by itself. The build machine runs everything
// as an administrator, where WebView2 takes such a setting only from this place, so it is set for the length of the check.
const policy = 'HKLM\\SOFTWARE\\Policies\\Microsoft\\Edge\\WebView2\\AdditionalBrowserArguments';
const set = spawnSync('reg', ['add', policy, '/v', 'prism-power-app.exe', '/d', '--remote-debugging-port=9333', '/f']);
must(set.status === 0, 'the window can be read (this check needs administrator rights)');
const app = spawn(program, [saved], { stdio: 'inherit' });
try {
  const page = await until('the window opens', async () => (await (await fetch('http://127.0.0.1:9333/json')).json()).find((p) => p.type === 'page'));
  const socket = new WebSocket(page.webSocketDebuggerUrl);
  await new Promise((done, failed) => Object.assign(socket, { onopen: done, onerror: failed }));
  let id = 0;
  const send = (method, params = {}) =>
    new Promise((done) => {
      const mine = ++id;
      const hear = (m) => {
        const said = JSON.parse(m.data);
        if (said.id !== mine) return;
        socket.removeEventListener('message', hear);
        done(said.result);
      };
      socket.addEventListener('message', hear);
      socket.send(JSON.stringify({ id: mine, method, params }));
    });
  const read = async (what) => (await send('Runtime.evaluate', { expression: what })).result.value;
  await until('it opens the saved plan and gives its answer, 128', async () => (await read(`document.querySelector('.figure').textContent`)).startsWith('128 participants'));
  must((await read(`document.querySelector('.file').textContent`)) === 'A plan é.prismpower', 'it names the file');
  if (picture) writeFileSync(picture, Buffer.from((await send('Page.captureScreenshot')).data, 'base64'));
  await read(`document.querySelector('.titlebar button[title=F1]').click()`);
  await until('the help opens', () => read(`!!document.querySelector('.contents')`));
  must(app.exitCode === null, 'it is still running');
} catch (e) {
  console.log(`exit code: ${app.exitCode}`, spawnSync('tasklist', ['/v', '/fi', 'imagename eq prism-power-app.exe'], { encoding: 'utf8' }).stdout);
  throw e;
} finally {
  spawnSync('reg', ['delete', policy, '/v', 'prism-power-app.exe', '/f']);
  app.kill();
}

await wait(2000);
spawnSync(join(folder, 'uninstall.exe'), ['/S']);
await until('uninstalling removes the program', () => !existsSync(program));
must(!existsSync(startMenu), 'and its Start menu entry');
must(existsSync(saved), 'and leaves saved plans alone');
process.exit(0);
