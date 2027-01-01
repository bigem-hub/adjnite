import { defineConfig, devices } from '@playwright/test';

/**
 * adjnite Playwright config (Phase 2 skeleton).
 * Run only against local synthetic fixtures or an authorized isolated staging env.
 */
const baseURL = process.env.ADJNITE_E2E_BASE_URL ?? 'http://127.0.0.1:3000';

export default defineConfig({
  testDir: './specs',
  outputDir: '../../artifacts/playwright',
  fullyParallel: true,
  forbidOnly: !!process.env.CI,
  retries: process.env.CI ? 2 : 0,
  workers: process.env.CI ? 1 : undefined,
  reporter: [
    ['html', { outputFolder: '../../artifacts/playwright-report', open: 'never' }],
    ['junit', { outputFile: '../../artifacts/playwright-results.xml' }],
    ['list'],
  ],
  use: {
    baseURL,
    trace: 'retain-on-failure',
    screenshot: 'only-on-failure',
    video: 'retain-on-failure',
  },
  projects: [
    { name: 'chromium', use: { ...devices['Desktop Chrome'] } },
  ],
  webServer: process.env.ADJNITE_E2E_NO_WEB_SERVER
    ? undefined
    : {
        command: 'npm run dev:e2e',
        cwd: '../../apps/web',
        url: baseURL,
        reuseExistingServer: false,
        timeout: 120_000,
      },
});
