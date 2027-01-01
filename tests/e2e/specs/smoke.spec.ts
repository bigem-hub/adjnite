import { test, expect } from '@playwright/test';

test.describe('adjnite web smoke (skeleton)', () => {
  test.skip(true, 'Phase 2: enable when Pane 2 delivers apps/web with dev:e2e fixture mode');

  test('home page loads', async ({ page }) => {
    await page.goto('/');
    await expect(page).toHaveTitle(/adjnite/i);
  });
});
