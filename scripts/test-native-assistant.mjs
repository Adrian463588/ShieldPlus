import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdtemp, mkdir, readFile, writeFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';

const [desktopExe, model, output = 'target/native-assistant'] = process.argv.slice(2);
if (!desktopExe || !model) {
  throw new Error('Supply the Windows desktop EXE path and an installed local Ollama model tag.');
}

const require = createRequire(import.meta.url);
const { chromium } = require(process.env.SHIELDPLUS_PLAYWRIGHT_CORE || 'playwright-core');
const data = await mkdtemp(join(tmpdir(), 'shieldplus-native-'));
const evidence = resolve(output);
await mkdir(evidence, { recursive: true });
const fixture = join(data, 'benign.txt');
const original = 'ShieldPlus native inspection fixture.\n';
await writeFile(fixture, original);

const app = spawn(resolve(desktopExe), [], {
  windowsHide: true,
  stdio: 'ignore',
  env: {
    ...process.env,
    WEBVIEW2_USER_DATA_FOLDER: data,
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: '--remote-debugging-port=0 --remote-debugging-address=127.0.0.1',
  },
});

async function waitForCdp() {
  for (let attempt = 0; attempt < 120; attempt += 1) {
    if (app.exitCode !== null) throw new Error(`Desktop exited with code ${app.exitCode}`);
    try {
      const info = await readFile(join(data, 'EBWebView', 'DevToolsActivePort'), 'utf8');
      const port = Number(info.split(/\r?\n/)[0]);
      if (port > 0) return `http://127.0.0.1:${port}`;
    } catch (reason) {
      if (reason.code !== 'ENOENT') throw reason;
    }
    await delay(250);
  }
  throw new Error('WebView2 did not expose its process-local test endpoint.');
}

let browser;
try {
  browser = await chromium.connectOverCDP(await waitForCdp());
  const context = browser.contexts()[0];
  const page = context.pages()[0] ?? await context.waitForEvent('page', { timeout: 15_000 });
  await page.getByRole('heading', { name: 'Dashboard' }).waitFor();
  const launcher = page.getByRole('button', { name: 'Assistant', exact: true });
  await launcher.click();
  const panel = page.getByRole('complementary', { name: 'Assistant' });
  const chooser = panel.getByLabel('Ollama model');
  const installedModel = chooser.locator('option').filter({ hasText: model }).first();
  if (!await installedModel.waitFor({ state: 'attached', timeout: 10_000 }).then(() => true).catch(() => false)) {
    await panel.getByRole('button', { name: 'Refresh' }).click();
    await installedModel.waitFor({ state: 'attached' });
  }
  await chooser.selectOption(model);
  await panel.getByRole('button', { name: 'Refresh' }).click();
  await installedModel.waitFor({ state: 'attached' });
  assert.equal(await chooser.inputValue(), model);
  console.log(JSON.stringify({ check: 'modelPickerRefresh', selectedTagPreserved: true, eligibleModels: await chooser.locator('option').count() - 1 }));
  const input = panel.getByRole('textbox', { name: 'Ask ShieldPlus' });

  await input.fill('Lakukan quick scan.');
  await panel.getByRole('button', { name: 'Send' }).click();
  await panel.getByRole('button', { name: 'Start scan' }).waitFor();
  await panel.getByRole('button', { name: 'Cancel', exact: true }).click();
  await input.fill('scan a folder');
  await panel.getByRole('button', { name: 'Send' }).click();
  await panel.getByRole('button', { name: 'Open in ShieldPlus' }).click();
  assert.match(new URL(page.url()).hash, /scan\?tab=custom/);
  assert.equal(await launcher.evaluate((button) => button === document.activeElement), true);
  console.log(JSON.stringify({ check: 'assistantReviewAndRoute', quick: 'cancelled before dispatch', custom: 'opened trusted target entry' }));

  await page.getByRole('button', { name: 'Utilities', exact: true }).click();
  const deviceTab = page.getByRole('tab', { name: 'Device', exact: true });
  if (await deviceTab.count()) {
    await deviceTab.click();
  } else {
    await page.getByRole('button', { name: 'Open device inspection' }).click();
  }
  await page.getByRole('button', { name: 'Sample resources' }).click();
  await page.getByText('CPU usage', { exact: true }).waitFor();
  const fileControl = page.getByLabel('Local file path');
  await fileControl.fill(fixture);
  const inspect = page.getByRole('button', { name: 'Inspect file' });
  await inspect.click();
  const sha = createHash('sha256').update(original).digest('hex');
  await page.getByText(sha, { exact: true }).waitFor();
  const isolated = process.env.GITHUB_ACTIONS === 'true' && process.env.RUNNER_ENVIRONMENT === 'github-hosted';
  if (isolated) {
    await page.getByRole('button', { name: 'Set baseline' }).click();
    await page.getByText('Content matches baseline', { exact: true }).waitFor();
    await writeFile(fixture, 'Changed benign fixture.\n');
    await page.reload();
    await page.getByRole('button', { name: 'Check saved file' }).click();
    await page.getByText('Content changed from baseline', { exact: true }).waitFor();
    page.once('dialog', (dialog) => void dialog.accept());
    await page.getByRole('button', { name: 'Remove baseline' }).click();
    await page.getByRole('button', { name: 'Check saved file' }).waitFor({ state: 'hidden' });
    await page.getByRole('button', { name: 'Sample resources' }).click();
    await page.getByText('CPU usage', { exact: true }).waitFor();
  }
  await fileControl.fill(join(process.env.WINDIR, 'System32', 'cmd.exe'));
  await inspect.click();
  await page.getByText(/PE · machine 0x[0-9a-f]+ · \d+ sections/).waitFor();
  const embeddedSignature = await page.getByText(/Verified using Windows trust cache|No embedded signature found|Windows could not verify the signature offline/).textContent();
  console.log(JSON.stringify({ check: 'readSystemPeMetadata', embeddedSignature }));
  await fileControl.fill('');
  const sample = await page.locator('.kv-list').first().textContent();
  assert.match(sample, /CPU usage\d+%/);
  assert.match(sample, /Memory in use\d/);
  await page.screenshot({ path: join(evidence, 'device-native.png') });
  console.log(JSON.stringify({ check: 'deviceAndFileInspection', actualResources: true, verifiedHash: true, baselinePersistence: isolated ? 'passed' : 'not run on host' }));

  await page.getByRole('button', { name: 'List installed apps' }).click();
  await page.locator('.app-inventory li').first().waitFor();
  console.log(JSON.stringify({ check: 'softwareInventory', entries: await page.locator('.app-inventory li').count() }));

  await page.getByRole('button', { name: 'Dashboard', exact: true }).click();
  await launcher.click();
  await installedModel.waitFor({ state: 'attached' });
  const cloud = await chooser.locator('option').filter({ hasText: / · Cloud$/ }).first().getAttribute('value', { timeout: 1000 }).catch(() => null);
  if (cloud) {
    await chooser.selectOption(cloud);
    await input.fill('Say the single English word ready.');
    await panel.getByRole('button', { name: 'Send' }).click();
    await panel.getByText('approve cloud use', { exact: false }).waitFor();
    console.log(JSON.stringify({ check: 'cloudUnapproved', refused: true }));
  }
  await chooser.selectOption(model);
  const log = panel.getByRole('log');
  await input.fill('Say the single English word ready.');
  const started = performance.now();
  await panel.getByRole('button', { name: 'Send' }).click();
  const assistantText = log.getByText('Assistant', { exact: true }).last();
  const result = await Promise.race([
    assistantText.waitFor({ timeout: 175_000 }).then(() => 'text'),
    panel.getByRole('alert').waitFor({ timeout: 175_000 }).then(() => 'error'),
  ]);
  assert.equal(result, 'text', (await panel.getByRole('alert').allTextContents()).join(' '));
  const first = Math.round(performance.now() - started);
  await panel.getByRole('button', { name: 'Stop', exact: true }).waitFor({ state: 'hidden', timeout: 120_000 });
  assert.match(await log.textContent(), /Assistant\s*\S+/);
  console.log(JSON.stringify({ check: 'realLocalReply', model, firstVisibleMs: first, totalMs: Math.round(performance.now() - started) }));
  await page.screenshot({ path: join(evidence, 'assistant-native.png') });

  await input.fill('Count from 1 to 200 slowly, writing one number on each line.');
  await panel.getByRole('button', { name: 'Send' }).click();
  await log.getByText('Assistant', { exact: true }).nth(1).waitFor({ timeout: 120_000 });
  await panel.getByRole('button', { name: 'Stop', exact: true }).click();
  await panel.getByText('Reply stopped.', { exact: true }).waitFor();
  console.log(JSON.stringify({ check: 'stopLocalStream', cancelled: true }));
  await panel.getByRole('button', { name: 'Clear chat' }).click();
  await log.getByText('Ask a question or choose an action.').waitFor();
  await panel.getByRole('button', { name: 'Close', exact: true }).press('Escape');
  assert.equal(await launcher.evaluate((button) => button === document.activeElement), true);
  console.log(JSON.stringify({ check: 'clearChatAndKeyboardDismiss', passed: true }));
} finally {
  await browser?.close();
  app.kill();
}
