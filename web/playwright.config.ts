import { defineConfig, devices } from '@playwright/test';
const external = process.env.BACKSTITCH_URL;
export default defineConfig({
  testDir: './e2e',
  fullyParallel: true,
  reporter: [['list']],
  use: { baseURL: external ?? 'http://127.0.0.1:4371/', trace: process.env.CI ? 'on' : 'retain-on-failure' },
  projects: [
    { name: 'desktop', use: { ...devices['Desktop Chrome'], viewport: { width: 1360, height: 900 } } },
    { name: 'mobile', use: { ...devices['Pixel 7'] } },
  ],
  webServer: external ? undefined : { command: 'npm run preview -- --host 127.0.0.1', url: 'http://127.0.0.1:4371/', reuseExistingServer: false },
});
