import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { readFile } from 'node:fs/promises';

const errors: string[] = [];
test.beforeEach(async ({ page }) => {
  errors.length = 0;
  page.on('pageerror', (e) => errors.push(e.message));
  page.on('console', (m) => { if (m.type() === 'error') errors.push(m.text()); });
  await page.goto('./');
  await expect(page.locator('.line').first()).toBeVisible();
});
test.afterEach(() => expect(errors).toEqual([]));

const mobile = (page: Page) => (page.viewportSize()?.width ?? 0) < 900;
const openTimeline = async (page: Page) => { if (mobile(page)) await page.getByRole('button', { name: /^Timeline/ }).click(); };
const file = async (page: Page, name: string) => { await page.locator('.menu summary').click(); await page.getByRole('button', { name }).click(); };
const closeSheet = async (page: Page) => { if (mobile(page)) await page.locator('.detail .close').click(); };

test('follows a decision to its lines, corrects it, and reverses the correction', async ({ page }) => {
  const line = page.getByRole('button', { name: /Switching to on-publish updates/ }).first();
  await line.click();
  const detail = page.getByRole('complementary', { name: 'Selected passage and decision' });
  await expect(detail.getByRole('heading', { name: /on-publish/ })).toBeVisible();
  await expect(detail.locator('figure')).toHaveCount(2);
  await expect(detail.locator('.cited').first()).toContainText('on-publish');
  await closeSheet(page);

  await openTimeline(page);
  await page.locator('.step', { hasText: 'keyword ranking' }).click();
  await expect(detail.locator('.chip')).toHaveText('Unconfirmed');
  await detail.getByLabel('Set the order against').selectOption({ index: 0 });
  await detail.getByRole('button', { name: 'This came after' }).click();
  await expect(detail.locator('.chip')).toHaveText('Current');
  await closeSheet(page);
  await page.getByRole('button', { name: 'Undo' }).click();
  await expect(page.getByRole('status')).toHaveText('Undone.');
  await page.locator('.step', { hasText: 'keyword ranking' }).click();
  await expect(detail.locator('.chip')).toHaveText('Unconfirmed');
  await closeSheet(page);
  await page.getByRole('button', { name: 'Redo' }).click();

  const downloading = page.waitForEvent('download');
  await file(page, 'Download the handoff');
  const text = await readFile(await (await downloading).path(), 'utf8');
  expect(text).toContain('# Decision handoff');
  expect(text).toContain('Meeting notes line');
});

test('supplies a missing decision and marks an unread line', async ({ page }) => {
  await openTimeline(page);
  await expect(page.getByText(/mentions “budget”/)).toBeVisible();
  await page.getByLabel(/You know the budget decision/).fill('Budget capped for the pilot');
  await page.getByRole('button', { name: 'Add, marked as yours' }).click();
  await expect(page.getByText(/mentions “budget”/)).toHaveCount(0);
  if (mobile(page)) await page.getByRole('button', { name: 'Transcript' }).click();
  await page.getByRole('button', { name: /single sign-on/ }).click();
  await page.getByLabel('Topic', { exact: true }).fill('access');
  await page.getByRole('button', { name: 'Mark as a decision' }).click();
  await expect(page.getByRole('status')).toHaveText('Marked as a decision.');
});

test('rejects bad input without changing the accepted desk', async ({ page }) => {
  const before = await page.locator('.reading').innerHTML();
  await page.locator('[data-restore]').setInputFiles({ name: 'bad.json', mimeType: 'application/json', buffer: Buffer.from('{"schema":"nope"}') });
  await expect(page.getByRole('status')).toContainText('Nothing changed.');
  expect(await page.locator('.reading').innerHTML()).toBe(before);
  await file(page, 'Add a transcript');
  const dialog = page.getByRole('dialog');
  await dialog.getByLabel('Name').fill('broken');
  await dialog.getByLabel('Format').selectOption('vtt');
  await dialog.getByLabel('Text').fill('not a transcript');
  await dialog.getByRole('button', { name: 'Add to desk' }).click();
  await expect(dialog.getByRole('alert')).toContainText('WEBVTT');
  await expect(dialog.getByLabel('Text')).toHaveValue('not a transcript');
  await page.keyboard.press('Escape');
  await expect(dialog).toBeHidden();
  expect(await page.locator('.reading').innerHTML()).toBe(before);
});

test('survives a reload, restores a saved copy, and recovers from corrupt storage', async ({ page }) => {
  await page.getByRole('button', { name: /semantic reranking/ }).first().click();
  await page.getByText('Correct the reading').click();
  await page.getByRole('button', { name: 'This is not a decision' }).click();
  await closeSheet(page);
  await page.reload();
  await expect(page.getByRole('button', { name: 'Undo' })).toBeEnabled();
  const downloading = page.waitForEvent('download');
  await file(page, 'Save a copy of the desk');
  const saved = await readFile(await (await downloading).path());
  page.once('dialog', (d) => d.accept());
  await file(page, 'Clear the desk');
  await expect(page.getByRole('heading', { name: 'An empty desk' })).toBeVisible();
  await page.locator('[data-restore]').setInputFiles({ name: 'desk.json', mimeType: 'application/json', buffer: saved });
  await expect(page.getByRole('status')).toContainText('receipts verified');
  await expect(page.getByRole('button', { name: 'Undo' })).toBeEnabled();
  await page.evaluate(() => localStorage.setItem('backstitch.workspace.v1', '{bad'));
  await page.reload();
  await expect(page.getByRole('status')).toContainText('could not be verified');
});

test('adds a transcript of your own to an empty desk', async ({ page }) => {
  page.once('dialog', (d) => d.accept());
  await file(page, 'Clear the desk');
  await page.getByRole('main').getByRole('button', { name: 'Add a transcript' }).click();
  const dialog = page.getByRole('dialog');
  await dialog.getByLabel(/^File/).setInputFiles({ name: 'call.vtt', mimeType: 'text/vtt', buffer: Buffer.from('WEBVTT\n\n00:01.000 --> 00:02.000\n<v Lee>We decided to ship Friday\n') });
  await expect(dialog.getByLabel('Format')).toHaveValue('vtt');
  await dialog.getByRole('button', { name: 'Add to desk' }).click();
  await expect(page.locator('.line.current')).toContainText('ship Friday');
});

test('works from the keyboard, fits the screen and passes automated accessibility rules', async ({ page }) => {
  const line = page.getByRole('button', { name: /build the index nightly/ }).first();
  await line.focus();
  await page.keyboard.press('Enter');
  if (mobile(page)) {
    await expect(page.locator('.detail .close')).toBeFocused();
    await page.keyboard.press('Escape');
    await expect(line).toBeFocused();
    await line.click();
    await expect(page.locator('.detail')).toBeInViewport();
  } else await expect(line).toBeFocused();
  expect(await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth)).toBeLessThanOrEqual(0);
  await page.emulateMedia({ reducedMotion: 'reduce' });
  const result = await new AxeBuilder({ page }).analyze();
  expect(result.violations.map((v) => `${v.id}: ${v.nodes[0]?.target.join(' ')}`)).toEqual([]);
});

test('asks only what can change the answer, and the answer can be taken back', async ({ page }) => {
  await openTimeline(page);
  const question = page.getByRole('group', { name: /ranking.*which came later/i });
  await expect(question).toContainText('One answer settles this.');
  await expect(page.getByRole('group', { name: /index.*which came later/i })).toHaveCount(0);
  await question.getByRole('button', { name: /Both stand/ }).click();
  await expect(question).toHaveCount(0);
  await page.getByRole('button', { name: 'Undo' }).click();
  await question.getByRole('button', { name: /semantic reranking/ }).click();
  await expect(question).toHaveCount(0);
  await expect(page.locator('.thread', { hasText: 'ranking' }).locator('h3')).toContainText('Settled');
  await page.getByRole('button', { name: 'Undo' }).click();
  await expect(question).toBeVisible();
});

test('the file menu is reachable by keyboard and returns focus', async ({ page }) => {
  const summary = page.locator('.menu summary');
  await summary.focus();
  await page.keyboard.press('Enter');
  await expect(page.getByRole('button', { name: 'Clear the desk' })).toBeInViewport();
  await page.keyboard.press('Escape');
  await expect(summary).toBeFocused();
  await expect(page.getByRole('button', { name: 'Clear the desk' })).toBeHidden();
});
