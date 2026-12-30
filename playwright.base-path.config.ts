import { defineConfig, devices } from '@playwright/test';

export default defineConfig({
  testDir: './tests/e2e-base-path',
  fullyParallel: false,
  forbidOnly: !!process.env.CI,
  retries: process.env.CI ? 2 : 0,
  workers: 1,
  reporter: 'list',
  use: {
    baseURL: 'http://localhost:8082',
    trace: 'on-first-retry',
  },
  projects: [
    {
      name: 'chromium',
      use: { ...devices['Desktop Chrome'] },
    },
  ],
  webServer: {
    command: 'rm -f ./data/test-base-path.db && APP_BASE_PATH=/rezepte PORT=8082 TEST_DATABASE_URL=./data/test-base-path.db cargo run',
    url: 'http://localhost:8082/rezepte/health',
    reuseExistingServer: false,
    stdout: 'pipe',
    stderr: 'pipe',
  },
});
