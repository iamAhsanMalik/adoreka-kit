import { expect, test } from "@playwright/test";

test.describe("Charts & WorldMap interactive E2E parity", () => {
  test("Area chart: keyboard tooltip nav, legend aria-pressed protection, and click selection", async ({
    page,
  }) => {
    await page.goto("/#/charts", { waitUntil: "domcontentloaded" });
    const chart = page.locator("[data-chart]").first();
    const canvas = chart.locator("[data-chart-canvas]");
    await expect(canvas).toBeVisible();

    // Keyboard navigation activates tooltip and Escape dismisses it.
    await canvas.focus();
    await page.keyboard.press("ArrowRight");
    const tooltip = chart.locator('[data-chart-tooltip][data-active="true"]');
    await expect(tooltip).toBeVisible();
    await page.keyboard.press("End");
    const endLabel = await tooltip.locator("[data-tooltip-label]").textContent();
    await page.keyboard.press("Home");
    const homeLabel = await tooltip.locator("[data-tooltip-label]").textContent();
    expect(homeLabel).not.toBe(endLabel);
    await page.keyboard.press("Escape");
    await expect(tooltip).toHaveCount(0);

    // Legend button toggles aria-pressed and keeps at least 1 series visible.
    const legendBtns = chart.locator("[data-chart-legend-item]");
    const count = await legendBtns.count();
    if (count >= 2) {
      await expect(legendBtns.first()).toHaveAttribute("aria-pressed", "true");
      await legendBtns.first().click();
      await expect(legendBtns.first()).toHaveAttribute("aria-pressed", "false");
      await legendBtns.first().click();
      await expect(legendBtns.first()).toHaveAttribute("aria-pressed", "true");
    }

    // Click highlights selection with a sticky tooltip (stays pinned after mouse leaves)
    // and Escape clears it while keeping axis labels high-contrast.
    await canvas.click();
    await expect(chart).toHaveAttribute("data-has-selection", "true");
    await page.mouse.move(0, 0);
    await expect(
      chart.locator('[data-chart-tooltip][data-active="true"][data-selected="true"]')
    ).toBeVisible();
    const labelOpacity = await chart
      .locator('text[data-part="label"]')
      .first()
      .getAttribute("opacity");
    if (labelOpacity !== null) {
      expect(labelOpacity).toBe("1");
    }
    await canvas.focus();
    await page.keyboard.press("Escape");
    await expect(chart).toHaveAttribute("data-has-selection", "false");
  });

  test("Scales & Export Lab: dual Y-axis right ticks, drag brush zoom, reset, and SVG/CSV output", async ({
    page,
  }) => {
    await page.goto("/#/charts/scales-export", { waitUntil: "domcontentloaded" });
    await page.getByRole("button", { name: "Dual Y + Brush" }).click();

    const chart = page.locator("[data-chart]").first();
    const canvas = chart.locator("[data-chart-canvas]");
    await canvas.scrollIntoViewIfNeeded();
    await expect(canvas).toBeVisible();
    await expect(canvas.locator('text[text-anchor="start"]').first()).toBeVisible();
    await page.waitForTimeout(100);

    const box = await canvas.boundingBox();
    expect(box).not.toBeNull();
    if (box) {
      await page.mouse.move(box.x + box.width * 0.2, box.y + box.height * 0.5);
      await page.mouse.down();
      await page.mouse.move(box.x + box.width * 0.75, box.y + box.height * 0.5, { steps: 8 });
      await page.mouse.up();
    }
    await expect(chart).toHaveAttribute("data-zoomed", "true");
    await page.getByRole("button", { name: "Reset Brush" }).click();
    await expect(chart).toHaveAttribute("data-zoomed", "false");

    await expect(page.locator("pre").first()).toContainText("<svg");
    await expect(page.locator("pre").nth(1)).toContainText("Revenue");
  });

  test("WorldMap: 177 countries, isolated selection overlay, keyboard tooltip, and projection toggle", async ({
    page,
  }) => {
    await page.goto("/#/charts/world-map", { waitUntil: "domcontentloaded" });
    const map = page.locator("[data-world-map]").first();
    const canvas = map.locator("[data-world-map-canvas]");
    await expect(canvas).toBeVisible();

    // Keyboard navigation shows tooltip on the default 3D Globe view (front hemisphere rendered).
    const globePaths = map.locator('[data-world-map-land] path[data-part="country"]');
    await expect(globePaths.first()).toBeVisible();
    expect(await globePaths.count()).toBeGreaterThanOrEqual(100);

    await canvas.focus();
    await page.keyboard.press("ArrowRight");
    await expect(map.locator('[data-world-map-tooltip][data-active="true"]')).toBeVisible();

    // Switch to 2D Flat: all 177 countries are visible and land layer node identity persists on click.
    await page.getByRole("button", { name: "2D Flat" }).click();
    const flatPaths = map.locator('[data-world-map-land] path[data-part="country"]');
    await expect.poll(async () => flatPaths.count(), { timeout: 5_000 }).toBeGreaterThanOrEqual(170);
    const flatBrazil = map.locator('[data-world-map-land] path[data-country="Brazil"]');
    await expect(flatBrazil).toBeVisible();
    await page.evaluate(() => {
      (window as unknown as { __wmLand?: Element | null }).__wmLand =
        document.querySelector("[data-world-map-land]");
    });
    await flatBrazil.click({ force: true });
    await expect(
      map.locator('[data-world-map-selection] path[data-country="Brazil"][data-selected="true"]')
    ).toBeVisible();
    const sameLand = await page.evaluate(
      () =>
        document.querySelector("[data-world-map-land]") ===
        (window as unknown as { __wmLand?: Element | null }).__wmLand
    );
    expect(sameLand).toBe(true);
  });

  test("Perf Lab: Canvas2D rendering, theme redraw pixel change, and keyboard nav", async ({
    page,
  }) => {
    await page.goto("/#/charts/perf-lab", { waitUntil: "domcontentloaded" });
    await page.getByRole("button", { name: "Canvas2D" }).click();

    const canvasEl = page.locator('canvas[data-chart-canvas][data-renderer="canvas"]').first();
    await expect(canvasEl).toBeVisible();

    const before = await canvasEl.evaluate((el) => (el as HTMLCanvasElement).toDataURL());
    expect(before.length).toBeGreaterThan(1000);

    const themeBtn = page.getByRole("button", { name: /Switch to (light|dark) theme/i }).first();
    await themeBtn.click();
    await expect
      .poll(async () => canvasEl.evaluate((el) => (el as HTMLCanvasElement).toDataURL()), {
        timeout: 5_000,
      })
      .not.toBe(before);

    await canvasEl.focus();
    await page.keyboard.press("ArrowRight");
    await expect(page.locator('[data-chart-tooltip][data-active="true"]').first()).toBeVisible();
  });

  test("WorldMap: Svg <-> Canvas2D renderer toggle draws pixels and redraws on theme switch", async ({
    page,
  }) => {
    await page.goto("/#/charts/world-map", { waitUntil: "domcontentloaded" });
    const map = page.locator("[data-world-map]").first();
    await expect(map.locator('svg[data-world-map-canvas][data-renderer="svg"]')).toBeVisible();

    await page.getByRole("button", { name: "Canvas2D" }).click();
    const canvasEl = map.locator('canvas[data-world-map-canvas][data-renderer="canvas"]');
    await expect(canvasEl).toBeVisible();

    const before = await canvasEl.evaluate((el) => (el as HTMLCanvasElement).toDataURL());
    expect(before.length).toBeGreaterThan(1000);

    const themeBtn = page.getByRole("button", { name: /Switch to (light|dark) theme/i }).first();
    await themeBtn.click();
    await expect
      .poll(async () => canvasEl.evaluate((el) => (el as HTMLCanvasElement).toDataURL()), {
        timeout: 5_000,
      })
      .not.toBe(before);

    await page.getByRole("button", { name: "SVG" }).click();
    await expect(map.locator('svg[data-world-map-canvas][data-renderer="svg"]')).toBeVisible();
  });

  test("SyncGroup: sibling charts synchronize hover overlay and respect enabled toggle", async ({
    page,
  }) => {
    await page.goto("/#/charts/api/sync", { waitUntil: "domcontentloaded" });
    const group = page.locator("[data-chart-sync-group]");
    const charts = group.locator("[data-chart]");
    await expect(charts).toHaveCount(2);

    const firstCanvas = charts.first().locator("[data-chart-canvas]");
    await firstCanvas.focus();
    await page.keyboard.press("ArrowRight");
    await expect(charts.first().locator("[data-chart-overlay]")).toBeVisible();
    await expect(charts.nth(1).locator("[data-chart-overlay]")).toBeVisible();

    await page.getByRole("button", { name: "Sync: Off" }).click();
    await expect(group).toHaveAttribute("data-sync-enabled", "false");
    await expect(charts.nth(1).locator("[data-chart-overlay]")).toHaveCount(0);
  });

  test("Financial Candlestick: OHLC toggle, support/resistance lines, and click sticky tooltip", async ({
    page,
  }) => {
    await page.goto("/#/charts/financial", { waitUntil: "domcontentloaded" });
    const chart = page.locator('[data-chart][data-kind="candlestick"]').first();
    const canvas = chart.locator("[data-chart-canvas]");
    await expect(canvas).toBeVisible();

    await page.getByRole("button", { name: "Volatile" }).click();
    await page.getByRole("button", { name: "Support / Resistance" }).click();
    await expect(canvas).toContainText("Support $103");
    await expect(canvas).toContainText("Resistance $124");

    await page.getByRole("button", { name: "OHLC Bar" }).click();
    await canvas.click();
    await expect(chart).toHaveAttribute("data-has-selection", "true");
    await page.mouse.move(0, 0);
    await expect(
      chart.locator('[data-chart-tooltip][data-active="true"][data-selected="true"]')
    ).toBeVisible();
    await expect(page.getByText(/Selected candle:/)).toBeVisible();
  });
});
