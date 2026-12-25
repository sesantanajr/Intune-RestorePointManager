// Renders the SVG files of the repository to PNG, and the application icon to ICO.
//
//   node tools/render-images.mjs [part of a file or folder name]
//
// Needs Node.js 22 or later and Google Chrome or Microsoft Edge (or the path of a Chromium browser in CHROME).
// The PNG and ICO files are committed, so only whoever changes an image runs this.

import { spawn } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { basename, dirname, join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const branding = join(root, 'assets', 'branding');
const ICON_SIZES = [16, 20, 24, 32, 40, 48, 64, 128, 256];

const browserPath = [
  process.env.CHROME,
  'C:/Program Files/Google/Chrome/Application/chrome.exe',
  'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe',
  '/usr/bin/google-chrome',
  '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
].find((path) => path && existsSync(path));
if (!browserPath) throw new Error('No Chromium browser found; set CHROME.');

const profile = mkdtempSync(join(tmpdir(), 'render-images-'));
const browser = spawn(browserPath, [
  '--headless=new', '--remote-debugging-port=0', `--user-data-dir=${profile}`, '--no-first-run',
  '--force-color-profile=srgb', '--disable-lcd-text', 'about:blank',
], { stdio: ['ignore', 'ignore', 'pipe'] });

/** Minimal DevTools client: call(method, params) and once(event). */
async function connect() {
  const endpoint = await new Promise((resolve, reject) => {
    let text = '';
    browser.stderr.on('data', (chunk) => {
      text += chunk;
      const found = text.match(/ws:\/\/([^/]+)\/devtools/);
      if (found) resolve(`http://${found[1]}/json`);
    });
    browser.on('exit', (code) => reject(new Error(`The browser ended with code ${code}: ${text}`)));
  });
  const page = (await (await fetch(endpoint)).json()).find((target) => target.type === 'page');
  const socket = new WebSocket(page.webSocketDebuggerUrl);
  await new Promise((resolve) => socket.addEventListener('open', resolve, { once: true }));
  const pending = new Map();
  let last = 0;
  socket.addEventListener('message', ({ data }) => {
    const message = JSON.parse(data);
    const waiting = pending.get(message.id ?? message.method);
    if (!waiting) return;
    pending.delete(message.id ?? message.method);
    if (message.error) waiting.reject(new Error(message.error.message));
    else waiting.resolve(message.result ?? message.params);
  });
  const wait = (key) => new Promise((resolve, reject) => pending.set(key, { resolve, reject }));
  return {
    call(method, params = {}) {
      const id = ++last;
      const answer = wait(id);
      socket.send(JSON.stringify({ id, method, params }));
      return answer;
    },
    once: wait,
  };
}

const devtools = await connect();
await devtools.call('Page.enable');

/** PNG of an SVG file, `width` pixels wide. */
async function render(svgPath, width) {
  const svg = readFileSync(svgPath, 'utf8');
  const [, , , w, h] = svg.match(/viewBox="([\d.-]+) ([\d.-]+) ([\d.]+) ([\d.]+)"/);
  const height = Math.round((width * h) / w);
  await devtools.call('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });
  await devtools.call('Emulation.setDefaultBackgroundColorOverride', { color: { r: 0, g: 0, b: 0, a: 0 } });
  const page = `<style>*{margin:0}svg{display:block;width:${width}px;height:${height}px}</style>${svg}`;
  const loaded = devtools.once('Page.loadEventFired');
  await devtools.call('Page.navigate', { url: `data:text/html;charset=utf-8,${encodeURIComponent(page)}` });
  await loaded;
  const { data } = await devtools.call('Page.captureScreenshot', {
    format: 'png', clip: { x: 0, y: 0, width, height, scale: 1 }, captureBeyondViewport: true,
  });
  return Buffer.from(data, 'base64');
}

/** ICO with PNG images, supported since Windows Vista. */
function ico(images) {
  const header = Buffer.alloc(6 + images.length * 16);
  header.writeUInt16LE(1, 2);
  header.writeUInt16LE(images.length, 4);
  let offset = header.length;
  images.forEach(({ size, png }, index) => {
    const at = 6 + index * 16;
    header.writeUInt8(size % 256, at);
    header.writeUInt8(size % 256, at + 1);
    header.writeUInt16LE(1, at + 4);
    header.writeUInt16LE(32, at + 6);
    header.writeUInt32LE(png.length, at + 8);
    header.writeUInt32LE(offset, at + 12);
    offset += png.length;
  });
  return Buffer.concat([header, ...images.map(({ png }) => png)]);
}

const svgs = (folder) => (existsSync(folder) ? readdirSync(folder) : [])
  .filter((name) => name.endsWith('.svg')).map((name) => join(folder, name));
const jobs = [...svgs(branding), ...svgs(join(root, 'docs', 'images', 'diagrams'))]
  .filter((path) => relative(root, path).includes(process.argv[2] ?? ''));

try {
  for (const path of jobs) {
    // data-png-width in the SVG is the width of the PNG; without it, twice the size of the drawing.
    const text = readFileSync(path, 'utf8');
    const width = Number(text.match(/data-png-width="(\d+)"/)?.[1] ?? 2 * text.match(/viewBox="\S+ \S+ ([\d.]+)/)[1]);
    writeFileSync(path.replace(/\.svg$/, '.png'), await render(path, width));
    console.log(`${basename(path)} -> ${width}px`);
    if (basename(path) === 'app-icon.svg') {
      const images = [];
      for (const size of ICON_SIZES) images.push({ size, png: await render(path, size) });
      writeFileSync(join(branding, 'app-icon.ico'), ico(images));
      console.log(`app-icon.ico -> ${ICON_SIZES.join(', ')}`);
    }
  }
} finally {
  await Promise.race([devtools.call('Browser.close').catch(() => {}), new Promise((done) => setTimeout(done, 3000))]);
  await new Promise((done) => (browser.exitCode === null ? browser.once('exit', done) : done()));
  rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
}
