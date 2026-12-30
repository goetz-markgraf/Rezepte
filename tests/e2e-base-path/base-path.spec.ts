import { test, expect, type APIRequestContext, type Page } from '@playwright/test';

const BASE_PATH = '/rezepte';

async function seedRecipe(request: APIRequestContext, title: string, category = 'Mittagessen') {
  const response = await request.post(`${BASE_PATH}/api/test/seed-recipe`, {
    data: { title, categories: [category], planned_date: null },
  });
  expect(response.ok()).toBeTruthy();
}

async function createRecipe(page: Page, title: string) {
  await page.goto(`${BASE_PATH}/recipes/new`);
  await page.fill('input[name="title"]', title);
  await page.check('input[name="categories"][value="Mittagessen"]');
  await page.fill('textarea[name="ingredients"]', 'Zutaten');
  await page.fill('textarea[name="instructions"]', 'Anleitung');
  await page.click('button[type="submit"]');
  await expect(page).toHaveURL(/\/rezepte\/recipes\/\d+$/);
}

test.describe.serial('Konfigurierbarer Basispfad', () => {
  test.beforeEach(async ({ request }) => {
    const response = await request.post(`${BASE_PATH}/api/test/clear-recipes`);
    expect(response.ok()).toBeTruthy();
  });

  test('lädt Liste und alle Assets unter /rezepte', async ({ page, request }) => {
    // Given: Die Anwendung läuft mit APP_BASE_PATH=/rezepte
    // When: Die Startseite im Präfix geöffnet wird
    await page.goto(`${BASE_PATH}/`);

    // Then: HTML, Stylesheet, Skripte und Bilder verwenden das Präfix und laden erfolgreich
    await expect(page.locator('h1')).toHaveText('Rezepte');
    const stylesheet = page.locator('link[rel="stylesheet"]');
    const htmx = page.locator('script[src*="htmx"]');
    const icon = page.locator('link[rel="icon"]');
    const logo = page.locator('.site-title img');
    await expect(stylesheet).toHaveAttribute('href', `${BASE_PATH}/static/css/app.css`);
    await expect(htmx).toHaveAttribute('src', `${BASE_PATH}/static/htmx.js`);
    await expect(icon).toHaveAttribute('href', `${BASE_PATH}/static/img/logo.png`);
    await expect(logo).toHaveAttribute('src', `${BASE_PATH}/static/img/logo.png`);

    for (const url of [
      `${BASE_PATH}/static/css/app.css`,
      `${BASE_PATH}/static/htmx.js`,
      `${BASE_PATH}/static/img/logo.png`,
    ]) {
      const response = await request.get(url);
      expect(response.ok(), `${url} muss erfolgreich laden`).toBeTruthy();
    }
  });

  test('hält Navigation, Suche, Filter und Deep Links im Präfix', async ({ page, request }) => {
    // Given: Zwei Rezepte mit unterschiedlichen Kategorien existieren
    await seedRecipe(request, 'Brot zum Filtern', 'Brot');
    await seedRecipe(request, 'Pasta zur Suche', 'Mittagessen');

    // When: Gesucht, gefiltert und über die Navigation bewegt wird
    await page.goto(`${BASE_PATH}/`);
    await page.fill('input#q', 'Pasta');
    await page.click('form.search-form button[type="submit"]');
    await expect(page).toHaveURL(`${BASE_PATH}/?q=Pasta`);
    await expect(page.locator('#recipe-results')).toContainText('Pasta zur Suche');
    await expect(page.locator('#recipe-results')).not.toContainText('Brot zum Filtern');

    await page.goto(`${BASE_PATH}/?filter_collapsed=0`);
    await page.locator('.category-filter-btn', { hasText: 'Brot' }).click();
    await expect(page).toHaveURL(/\/rezepte\/\?.*kategorie=Brot/);
    await expect(page.locator('#recipe-results')).toContainText('Brot zum Filtern');
    await expect(page.locator('#recipe-results')).not.toContainText('Pasta zur Suche');

    await page.getByRole('link', { name: 'Wochenvorschau', exact: true }).click();
    await expect(page).toHaveURL(`${BASE_PATH}/wochenvorschau`);
    await page.locator('.site-title').click();
    await expect(page).toHaveURL(`${BASE_PATH}/`);

    // Then: Ein Deep Link behält Präfix, Query und Filterzustand
    await page.goto(`${BASE_PATH}/?q=Pasta&kategorie=Mittagessen`);
    await expect(page.locator('input#q')).toHaveValue('Pasta');
    await expect(page.locator('#recipe-results')).toContainText('Pasta zur Suche');
    await expect(page).toHaveURL(`${BASE_PATH}/?q=Pasta&kategorie=Mittagessen`);
  });

  test('durchläuft CRUD mit JavaScript vollständig unter /rezepte', async ({ page }) => {
    // Given: Die Anwendung läuft im Präfixbetrieb
    // When: Ein Rezept erstellt, bearbeitet und gelöscht wird
    await createRecipe(page, 'Präfix Rezept');
    await expect(page.locator('h1')).toHaveText('Präfix Rezept');

    await page.getByRole('link', { name: 'Bearbeiten', exact: true }).click();
    await expect(page).toHaveURL(/\/rezepte\/recipes\/\d+\/edit$/);
    await page.fill('input[name="title"]', 'Präfix Rezept aktualisiert');
    await page.click('button[type="submit"]');
    await expect(page).toHaveURL(/\/rezepte\/recipes\/\d+\?success=1$/);
    await expect(page.locator('.success')).toContainText('erfolgreich aktualisiert');

    await page.locator('a.btn-danger').click();
    await expect(page).toHaveURL(/\/rezepte\/recipes\/\d+\/confirm-delete$/);
    await page.locator('button.btn-danger').click();

    // Then: Auch der Delete-Redirect und die Erfolgsmeldung bleiben im Präfix
    await expect(page).toHaveURL(/\/rezepte\/\?deleted=/);
    await expect(page.locator('.success')).toContainText('Präfix Rezept aktualisiert');
    await expect(page.locator('#recipe-results')).not.toContainText('Präfix Rezept aktualisiert');
  });

  test('unterstützt Navigation und CRUD ohne JavaScript', async ({ browser }) => {
    // Given: Ein Browserkontext ohne JavaScript und mit derselben BaseURL
    const context = await browser.newContext({
      baseURL: 'http://localhost:8082',
      javaScriptEnabled: false,
    });
    const page = await context.newPage();

    // When: Navigation sowie Erstellen, Bearbeiten und Löschen ohne JS erfolgen
    await page.goto(`${BASE_PATH}/`);
    await page.getByRole('link', { name: 'Wochenvorschau', exact: true }).click();
    await expect(page).toHaveURL(`${BASE_PATH}/wochenvorschau`);
    await page.locator('.site-title').click();
    await createRecipe(page, 'Ohne JS Rezept');

    await page.getByRole('link', { name: 'Bearbeiten', exact: true }).click();
    await page.fill('input[name="title"]', 'Ohne JS aktualisiert');
    await page.click('button[type="submit"]');
    await expect(page).toHaveURL(/\/rezepte\/recipes\/\d+\?success=1$/);
    await page.locator('a.btn-danger').click();
    await page.locator('button.btn-danger').click();

    // Then: Der komplette Flow funktioniert mit ausschließlich serverseitigen URLs
    await expect(page).toHaveURL(/\/rezepte\/\?deleted=/);
    await expect(page.locator('.success')).toContainText('Ohne JS aktualisiert');
    await context.close();
  });

  test('verwendet präfixierte HTMX-URLs für die Duplikatprüfung', async ({ page, request }) => {
    // Given: Ein ähnliches Rezept existiert bereits
    await seedRecipe(request, 'HTMX Rezept');
    await page.goto(`${BASE_PATH}/recipes/new`);
    const title = page.locator('input[name="title"]');
    await expect(title).toHaveAttribute('hx-get', `${BASE_PATH}/recipes/check-duplicate`);

    // When: Die HTMX-Duplikatprüfung durch eine Titeländerung ausgelöst wird
    const responsePromise = page.waitForResponse((response) =>
      response.url().includes(`${BASE_PATH}/recipes/check-duplicate`),
    );
    await title.fill('HTMX Rezept');
    const response = await responsePromise;

    // Then: Der HTMX-Endpunkt und das gerenderte Partial bleiben im Präfix
    expect(response.ok()).toBeTruthy();
    await expect(page.locator('#duplicate-hint')).toContainText('Ähnliche Rezepte gefunden');
    await expect(page.locator('#duplicate-hint a')).toHaveAttribute(
      'href',
      /\/rezepte\/recipes\/\d+/,
    );
  });
});
