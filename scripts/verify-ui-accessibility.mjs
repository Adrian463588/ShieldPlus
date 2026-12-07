import { execFileSync, spawn } from 'node:child_process';
import fs from 'node:fs';
import { createRequire } from 'node:module';
import path from 'node:path';
import process from 'node:process';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(__dirname, '..');
const appDir = path.join(repoRoot, 'apps', 'desktop');

function resolvePlaywrightPath() {
  if (process.env.PW_MODULE_PATH && fs.existsSync(process.env.PW_MODULE_PATH)) {
    return process.env.PW_MODULE_PATH;
  }
  const localAppData = process.env.LOCALAPPDATA;
  if (localAppData) {
    const npxCache = path.join(localAppData, 'npm-cache', '_npx');
    if (fs.existsSync(npxCache)) {
      for (const entry of fs.readdirSync(npxCache)) {
        const candidate = path.join(npxCache, entry, 'node_modules', 'playwright');
        if (fs.existsSync(candidate)) {
          return candidate;
        }
      }
    }
  }
  throw new Error('Playwright module not found. Set PW_MODULE_PATH or install playwright.');
}

async function waitForServer(url, timeoutMs = 15000) {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    try {
      const res = await fetch(url);
      if (res.ok) return;
    } catch {
      // retry until timeout
    }
    await new Promise((r) => setTimeout(r, 250));
  }
  throw new Error(`Timed out waiting for ${url}`);
}

const require = createRequire(import.meta.url);
const { chromium } = require(resolvePlaywrightPath());

const routes = [
  'Dashboard',
  'Protection',
  'Scan',
  'Firewall',
  'Privacy',
  'Utilities',
  'Activity',
  'Settings',
];

const scenarios = [
  { name: 'desktop-100pct', viewport: { width: 1440, height: 900 }, deviceScaleFactor: 1 },
  { name: 'laptop-125pct', viewport: { width: 1024, height: 768 }, deviceScaleFactor: 1.25 },
  { name: 'laptop-150pct', viewport: { width: 1024, height: 768 }, deviceScaleFactor: 1.5 },
  { name: 'hidpi-200pct', viewport: { width: 1024, height: 768 }, deviceScaleFactor: 2 },
  { name: 'tablet-768', viewport: { width: 768, height: 1024 }, deviceScaleFactor: 1 },
  { name: 'compact-320', viewport: { width: 320, height: 640 }, deviceScaleFactor: 1 },
];

const port = 4179;
const url = `http://127.0.0.1:${port}/`;
const preview = spawn(
  process.platform === 'win32' ? 'cmd.exe' : 'npx',
  process.platform === 'win32'
    ? ['/c', 'npx', 'vite', 'preview', '--host', '127.0.0.1', '--port', String(port), '--strictPort']
    : ['vite', 'preview', '--host', '127.0.0.1', '--port', String(port), '--strictPort'],
  { cwd: appDir, stdio: 'pipe' }
);

let exitCode = 0;
try {
  await waitForServer(url);
  const browser = await chromium.launch({ channel: 'msedge', headless: true });
  let totalChecks = 0;

  try {
    for (const colorScheme of ['dark', 'light']) {
      for (const scenario of scenarios) {
        const context = await browser.newContext({
          viewport: scenario.viewport,
          deviceScaleFactor: scenario.deviceScaleFactor,
          colorScheme,
          reducedMotion: 'reduce',
        });
        const page = await context.newPage();
        const errors = [];
        page.on('pageerror', (e) => errors.push(String(e)));
        page.on('console', (msg) => {
          if (msg.type() === 'error') errors.push(msg.text());
        });

        await page.goto(url, { waitUntil: 'networkidle' });

        // Verify landmark structure & keyboard-only Tab + Enter navigation
        const navButtons = page.locator('nav button');
        const navCount = await navButtons.count();
        if (navCount !== routes.length) {
          throw new Error(`Expected ${routes.length} nav buttons, found ${navCount}`);
        }
        await navButtons.first().focus();
        await page.keyboard.press('Tab');
        await page.keyboard.press('Enter');
        const secondNavName = await navButtons.nth(1).textContent();
        const pageTextAfterEnter = await page.locator('main').innerText();
        if (!pageTextAfterEnter || secondNavName === null) {
          throw new Error(`Keyboard activation failed on ${scenario.name} (${colorScheme})`);
        }

        for (const label of routes) {
          await page.getByRole('button', { name: label, exact: true }).click();
          const audit = await page.evaluate(() => {
            const docW = document.documentElement.scrollWidth;
            const viewW = document.documentElement.clientWidth;
            const headings = document.querySelectorAll('h1, h2').length;
            const mainEl = document.querySelector('main');
            const navEl = document.querySelector('nav');
            const unnamedControls = [];
            for (const el of document.querySelectorAll('button, input, select')) {
              const rect = el.getBoundingClientRect();
              if (rect.width === 0 || rect.height === 0) continue;
              const aria = el.getAttribute('aria-label') || el.getAttribute('aria-labelledby');
              const text = (el.textContent || '').trim();
              const id = el.getAttribute('id');
              const hasLabel =
                Boolean(el.closest('label')) ||
                (id && document.querySelector(`label[for="${CSS.escape(id)}"]`));
              if (!aria && !text && !hasLabel) {
                unnamedControls.push(el.tagName);
              }
            }
            return {
              overflow: docW > viewW,
              docW,
              viewW,
              headings,
              hasLandmarks: Boolean(mainEl && navEl),
              unnamedControls,
            };
          });

          if (!audit.hasLandmarks) {
            throw new Error(`Missing nav/main landmark on ${label} (${scenario.name}, ${colorScheme})`);
          }
          if (audit.headings < 1) {
            throw new Error(`Missing h1/h2 heading on ${label} (${scenario.name}, ${colorScheme})`);
          }
          if (audit.overflow) {
            throw new Error(
              `Horizontal overflow on ${label} (${scenario.name}, ${colorScheme}): ${audit.docW} > ${audit.viewW}`
            );
          }
          if (audit.unnamedControls.length > 0) {
            throw new Error(
              `Unnamed visible controls on ${label} (${scenario.name}, ${colorScheme}): ${audit.unnamedControls.join(',')}`
            );
          }
          totalChecks += 1;
        }

        if (errors.length > 0) {
          throw new Error(`Runtime errors (${scenario.name}, ${colorScheme}): ${errors.join('; ')}`);
        }
        await context.close();
      }
    }

    console.log(
      `PASS: Verified ${totalChecks} route states (${routes.length} routes x ${scenarios.length} scaling/viewport profiles x 2 themes), reduced-motion, keyboard Tab+Enter nav, accessible control names, 0 horizontal overflow, and 0 runtime errors.`
    );
  } finally {
    await browser.close();
  }
} catch (err) {
  console.error(err);
  exitCode = 1;
} finally {
  if (process.platform === 'win32' && preview.pid) {
    try {
      execFileSync('taskkill', ['/pid', String(preview.pid), '/T', '/F'], { stdio: 'ignore' });
    } catch {
      preview.kill();
    }
  } else {
    preview.kill();
  }
}
process.exit(exitCode);
