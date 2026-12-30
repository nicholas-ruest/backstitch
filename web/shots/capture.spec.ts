import { expect, test } from '@playwright/test';

test('capture documentation screenshots', async ({ page }, info) => {
  await page.goto('./');
  await expect(page.locator('.line').first()).toBeVisible();
  const mobile = info.project.name === 'mobile';
  if (mobile) await page.getByRole('button', { name: /Switching to on-publish/ }).first().click();
  await page.screenshot({ path: `../docs/assets/${info.project.name}.png`, animations: 'disabled', scale: 'css' });
});
