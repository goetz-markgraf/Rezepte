import { test, expect } from '@playwright/test';

test.describe('Responsive Layout', () => {
  test.beforeEach(async ({ request }) => {
    const response = await request.post('/api/test/clear-recipes');
    expect(response.ok()).toBeTruthy();
    expect(await response.text()).toBe('OK');
  });

  async function getDocumentScrollWidth(page: import('@playwright/test').Page) {
    return page.evaluate(() =>
      Math.max(document.body.scrollWidth, document.documentElement.scrollWidth),
    );
  }

  async function expectWithinViewport(
    page: import('@playwright/test').Page,
    locator: import('@playwright/test').Locator,
  ) {
    const box = await locator.boundingBox();
    const innerWidth = await page.evaluate(() => window.innerWidth);
    expect(box).not.toBeNull();
    expect(box!.x).toBeGreaterThanOrEqual(0);
    expect(box!.x + box!.width).toBeLessThanOrEqual(innerWidth);
  }

  async function createRecipe(
    page: import('@playwright/test').Page,
    title: string,
    category: string
  ): Promise<string> {
    await page.goto('/recipes/new');
    await page.fill('input[name="title"]', title);
    await page.check(`input[name="categories"][value="${category}"]`);
    await page.click('button[type="submit"]');
    await expect(page).toHaveURL(/\/recipes\/\d+/);
    return page.url();
  }

  test.skip('Test 1: Rezept-Liste auf Mobile – kein horizontales Scrollen, Listeneinträge ≥44px hoch', async ({ page }) => {
    // Given: Mobile Viewport (iPhone 14)
    await page.setViewportSize({ width: 390, height: 844 });

    // Sicherstellen, dass mindestens ein Rezept vorhanden ist
    await createRecipe(page, `Mobile-Test-${Date.now()}`, 'Mittagessen');

    // When: Startseite aufrufen
    await page.goto('/');

    // Then: Kein horizontales Scrollen
    const scrollWidth = await page.evaluate(() => document.body.scrollWidth);
    const innerWidth = await page.evaluate(() => window.innerWidth);
    expect(scrollWidth).toBeLessThanOrEqual(innerWidth);

    // Then: Listeneintrag mindestens 44px hoch
    const recipeLink = page.locator('.recipe-item-link').first();
    await expect(recipeLink).toBeVisible();
    const box = await recipeLink.boundingBox();
    expect(box).not.toBeNull();
    expect(box!.height).toBeGreaterThanOrEqual(44);
  });

  test('Test 2: Rezept-Liste auf Desktop – main nicht über volle Breite, zentriert', async ({ page }) => {
    // Given: Desktop Viewport
    await page.setViewportSize({ width: 1280, height: 800 });

    // When: Startseite aufrufen
    await page.goto('/');

    // Then: main-Element nicht über volle Bildschirmbreite
    const mainBox = await page.locator('main').boundingBox();
    expect(mainBox).not.toBeNull();
    expect(mainBox!.width).toBeLessThan(1280);

    // Then: main-Element ist horizontal zentriert (linker Rand > 0)
    expect(mainBox!.x).toBeGreaterThan(0);
  });

  test('Test 3: Formular auf Mobile – kein horizontales Scrollen, Felder ≥44px, Speichern-Button ≥44px hoch', async ({ page }) => {
    // Given: Mobile Viewport
    await page.setViewportSize({ width: 390, height: 844 });

    // When: Neues Rezept Formular aufrufen
    await page.goto('/recipes/new');

    // Then: Kein horizontales Scrollen
    const scrollWidth = await page.evaluate(() => document.body.scrollWidth);
    const innerWidth = await page.evaluate(() => window.innerWidth);
    expect(scrollWidth).toBeLessThanOrEqual(innerWidth);

    // Then: Titel-Input mindestens 44px breit
    const titleInput = page.locator('input[name="title"]');
    await expect(titleInput).toBeVisible();
    const inputBox = await titleInput.boundingBox();
    expect(inputBox).not.toBeNull();
    expect(inputBox!.width).toBeGreaterThanOrEqual(44);

    // Then: Primärer Speichern-Button sichtbar und mindestens 44px hoch
    const submitBtn = page.locator('button[type="submit"].btn-primary');
    await expect(submitBtn).toBeVisible();
    const btnBox = await submitBtn.boundingBox();
    expect(btnBox).not.toBeNull();
    expect(btnBox!.height).toBeGreaterThanOrEqual(44);
  });

  test('Test 3b: Geplante Rezepte verursachen auf Mobile kein horizontales Scrollen', async ({ page, request }) => {
    // Given: Geplante Rezepte erzeugen Indikatoren über den gesamten Zehn-Tage-Picker.
    // Ein gemeinsamer UTC-Zeitpunkt vermeidet Mitternachtsgrenzfälle zwischen den Seeds.
    const title = 'Geplantes Rezept mit einem sehr langen Titel für den mobilen Tooltip';
    const now = Date.now();
    for (let offset = 1; offset <= 10; offset++) {
      const plannedDate = new Date(now + offset * 24 * 60 * 60 * 1000)
        .toISOString()
        .slice(0, 10);
      const response = await request.post('/api/test/seed-recipe', {
        data: {
          title,
          categories: ['Mittagessen'],
          planned_date: plannedDate,
        },
      });
      expect(response.ok()).toBeTruthy();
      expect(await response.text()).toMatch(/^\d+$/);
    }
    await page.setViewportSize({ width: 390, height: 844 });

    // When: Das Formular geöffnet und die Indikatoren an beiden Viewport-Rändern gewählt werden
    await page.goto('/recipes/new');
    const indicators = page.locator('.planned-indicator');
    await expect(indicators.first()).toBeVisible();
    expect(await indicators.count()).toBeGreaterThanOrEqual(8);
    const edgeIndexes = await indicators.evaluateAll((elements) => {
      let leftmostIndex = 0;
      let rightmostIndex = 0;
      let leftmostEdge = Number.POSITIVE_INFINITY;
      let rightmostEdge = Number.NEGATIVE_INFINITY;
      elements.forEach((element, index) => {
        const bounds = element.getBoundingClientRect();
        if (bounds.left < leftmostEdge) {
          leftmostEdge = bounds.left;
          leftmostIndex = index;
        }
        if (bounds.right > rightmostEdge) {
          rightmostEdge = bounds.right;
          rightmostIndex = index;
        }
      });
      return [leftmostIndex, rightmostIndex];
    });

    for (const index of edgeIndexes) {
      const indicator = indicators.nth(index);
      const tooltip = indicator.locator('.indicator-tooltip');
      const innerWidth = await page.evaluate(() => window.innerWidth);
      await expect(tooltip).not.toBeVisible();

      // Then: Der geschlossene Tooltip vergrößert die scrollbare Breite nicht
      expect(await getDocumentScrollWidth(page)).toBeLessThanOrEqual(innerWidth);

      // And: Der geöffnete Tooltip bleibt vollständig sichtbar und im Viewport
      await indicator.hover();
      await expect(tooltip).toBeVisible();
      await expect(tooltip).toHaveText(title);
      await expectWithinViewport(page, tooltip);
      expect(await getDocumentScrollWidth(page)).toBeLessThanOrEqual(innerWidth);

      // And: Nach dem Verlassen ist der Tooltip wieder layoutneutral
      await page.locator('h1').hover();
      await expect(tooltip).not.toBeVisible();
      expect(await getDocumentScrollWidth(page)).toBeLessThanOrEqual(innerWidth);
    }
  });

  test('Test 4: Navigation auf Mobile – Header vollständig sichtbar, site-title-Link korrekt', async ({ page }) => {
    // Given: Mobile Viewport
    await page.setViewportSize({ width: 390, height: 844 });

    // When: Startseite aufrufen
    await page.goto('/');

    // Then: Header und geschlossenes Menü verursachen kein horizontales Scrollen
    const headerBox = await page.locator('header').boundingBox();
    expect(headerBox).not.toBeNull();
    expect(headerBox!.x).toBeGreaterThanOrEqual(0);
    expect(headerBox!.width).toBeLessThanOrEqual(390);
    const menu = page.locator('#hamburger-dropdown');
    await expect(menu).not.toBeVisible();
    expect(await getDocumentScrollWidth(page)).toBeLessThanOrEqual(390);

    // And: Auch das geöffnete Menü bleibt vollständig im Viewport
    await page.locator('#hamburger-btn').click();
    await expect(menu).toBeVisible();
    await expectWithinViewport(page, menu);
    expect(await getDocumentScrollWidth(page)).toBeLessThanOrEqual(390);
    await page.keyboard.press('Escape');
    await expect(menu).not.toBeVisible();
    expect(await getDocumentScrollWidth(page)).toBeLessThanOrEqual(390);

    // Then: site-title-Link sichtbar mit korrektem href="/"
    const siteTitle = page.locator('.site-title');
    await expect(siteTitle).toBeVisible();
    const href = await siteTitle.getAttribute('href');
    expect(href).toBe('/');
  });

  test('Test 5: Rezept-Detailansicht auf Mobile – kein horizontales Scrollen, Aktionsbuttons ≥44px hoch', async ({ page }) => {
    // Given: Mobile Viewport und ein vorhandenes Rezept
    await page.setViewportSize({ width: 390, height: 844 });
    const detailUrl = await createRecipe(page, `Detail-Mobile-Test-${Date.now()}`, 'Snacks');
    const id = detailUrl.split('/').pop();

    // When: Detailseite mit Mobile Viewport aufrufen
    await page.goto(`/recipes/${id}`);

    // Then: Kein horizontales Scrollen
    const scrollWidth = await page.evaluate(() => document.body.scrollWidth);
    const innerWidth = await page.evaluate(() => window.innerWidth);
    expect(scrollWidth).toBeLessThanOrEqual(innerWidth);

    // Then: Aktionsbuttons (Bearbeiten, Zurück, Löschen) mindestens 44px hoch
    const editBtn = page.locator('.actions a.btn-primary').first();
    await expect(editBtn).toBeVisible();
    const editBox = await editBtn.boundingBox();
    expect(editBox).not.toBeNull();
    expect(editBox!.height).toBeGreaterThanOrEqual(44);

    const backBtn = page.locator('.actions a.btn-secondary').first();
    await expect(backBtn).toBeVisible();
    const backBox = await backBtn.boundingBox();
    expect(backBox).not.toBeNull();
    expect(backBox!.height).toBeGreaterThanOrEqual(44);

    const deleteBtn = page.locator('.actions a.btn-danger').first();
    await expect(deleteBtn).toBeVisible();
    const deleteBox = await deleteBtn.boundingBox();
    expect(deleteBox).not.toBeNull();
    expect(deleteBox!.height).toBeGreaterThanOrEqual(44);
  });
});
