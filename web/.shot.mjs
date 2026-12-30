import { chromium, devices } from '@playwright/test';
const b = await chromium.launch();
for (const [n, o] of [['d', { viewport: { width: 1360, height: 900 } }], ['m', devices['Pixel 7']]]) {
  const p = await (await b.newContext(o)).newPage();
  const errs = []; p.on('pageerror', (e) => errs.push(e.message)); p.on('console', (m) => m.type() === 'error' && errs.push(m.text()));
  await p.goto('http://127.0.0.1:4317/'); await p.waitForSelector('.line');
  await p.screenshot({ path: `/tmp/bs-${n}.png` });
  if (n === 'm') { await p.click('.line.current >> nth=0'); await p.waitForTimeout(400); await p.screenshot({ path: '/tmp/bs-m2.png' }); }
  console.log(n, errs);
}
await b.close();
