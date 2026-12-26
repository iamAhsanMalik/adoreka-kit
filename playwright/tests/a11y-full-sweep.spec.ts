import { test, expect } from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";

const ROUTES = [
  "#/landing",
  "#/docs",
  "#/docs/features",
  "#/docs/architecture",
  "#/charts",
  "#/charts/line",
  "#/charts/bar",
  "#/charts/radial",
  "#/charts/financial",
  "#/charts/world-map",
  "#/charts/studio",
  "#/charts/scales-export",
  "#/charts/perf-lab",
  "#/charts/theming",
  "#/charts/api",
  "#/charts/api/world-map",
  "#/charts/api/sync",
  "#/charts/accessibility",
  "#/ui",
  "#/ui/forms",
  "#/ui/enterprise",
  "#/ui/api",
  "#/data-grid",
  "#/data-grid/compound",
  "#/data-grid/filters",
  "#/data-grid/layout",
  "#/data-grid/remote",
  "#/data-grid/virtual",
  "#/data-grid/api",
  "#/showcase",
  "#/harness",
];

const WCAG_TAGS = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"];

// External dx-docs-kit shell markup tracked separately upstream in docs-kit:
// - .kit-table-scroll (scrollable-region-focusable)
// - .kit-built-card / .kit-footer / .dx-pager-card (shell link/pager contrast)
// - .dx-pkg-trigger / .dx-accent-dot (shell chrome outside <main>)
const EXTERNAL_DOCS_KIT_EXCLUDES = [
  ".kit-table-scroll",
  ".kit-built-card",
  ".kit-footer",
  ".dx-pager-card",
  ".dx-pkg-trigger",
  ".dx-accent-dot",
];

for (const theme of ["light", "dark"] as const) {
  test.describe(`WCAG 2.2 AA full sweep (${theme})`, () => {
    for (const route of ROUTES) {
      test(`${route} has zero axe violations`, async ({ page }) => {
        await page.goto(`/${route}`, { waitUntil: "domcontentloaded" });
        await page.locator("main").first().waitFor({ state: "visible", timeout: 15_000 });

        const toggleName = theme === "light" ? /Switch to light theme/i : /Switch to dark theme/i;
        const themeBtn = page.getByRole("button", { name: toggleName });
        if ((await themeBtn.count()) > 0) {
          await themeBtn.first().click();
        }
        await page.evaluate((mode) => {
          document.documentElement.setAttribute("data-theme", mode);
          document.documentElement.classList.toggle("dark", mode === "dark");
          const harness = document.getElementById("harness-root");
          if (harness) harness.setAttribute("data-theme", mode);
        }, theme);

        await page.waitForTimeout(150);

        let builder = new AxeBuilder({ page })
          .include("main")
          .withTags(WCAG_TAGS);

        for (const selector of EXTERNAL_DOCS_KIT_EXCLUDES) {
          builder = builder.exclude(selector);
        }

        const results = await builder.analyze();
        expect(results.violations).toEqual([]);
      });
    }
  });
}
