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

// Batched UI per-component doc routes (one Playwright test per category per theme for speed).
const UI_COMPONENT_BATCHES: Record<string, string[]> = {
  "styled & actions": [
    "#/ui/button",
    "#/ui/badge",
    "#/ui/card",
    "#/ui/input",
    "#/ui/theme-styled",
    "#/ui/checkbox",
    "#/ui/choice-cards",
    "#/ui/copy-button",
    "#/ui/field",
    "#/ui/fieldset",
    "#/ui/form-field",
    "#/ui/label",
    "#/ui/number-field",
    "#/ui/otp-input",
    "#/ui/password-input",
    "#/ui/radio-group",
    "#/ui/rating",
    "#/ui/slider",
    "#/ui/split-button",
    "#/ui/switch",
    "#/ui/toggle",
    "#/ui/toggle-group",
  ],
  "selection & datetime": [
    "#/ui/search-field",
    "#/ui/combobox",
    "#/ui/command",
    "#/ui/file-dropzone",
    "#/ui/filter-toolbar",
    "#/ui/listbox",
    "#/ui/select",
    "#/ui/tag-group",
    "#/ui/tag-input",
    "#/ui/calendar",
    "#/ui/color-picker",
    "#/ui/date-picker",
    "#/ui/time-field",
  ],
  "overlays & navigation": [
    "#/ui/alert-dialog",
    "#/ui/command-palette",
    "#/ui/confirm-dialog",
    "#/ui/context-menu",
    "#/ui/dialog",
    "#/ui/drawer",
    "#/ui/hover-card",
    "#/ui/media-lightbox",
    "#/ui/popover",
    "#/ui/portal",
    "#/ui/tooltip",
    "#/ui/breadcrumb",
    "#/ui/dropdown-menu",
    "#/ui/language-switcher",
    "#/ui/menubar",
    "#/ui/mobile-bottom-nav",
    "#/ui/navbar",
    "#/ui/stepper",
    "#/ui/switcher",
    "#/ui/table-pagination",
    "#/ui/tabs",
    "#/ui/toolbar",
    "#/ui/user-menu",
  ],
  "layout & feedback": [
    "#/ui/accordion",
    "#/ui/app-shell",
    "#/ui/aspect-ratio",
    "#/ui/collapsible",
    "#/ui/dock",
    "#/ui/grid-layout",
    "#/ui/page-header",
    "#/ui/resizable",
    "#/ui/scroll-area",
    "#/ui/separator",
    "#/ui/sidebar-frame",
    "#/ui/status-bar",
    "#/ui/topbar-frame",
    "#/ui/alert",
    "#/ui/empty-state",
    "#/ui/loading-state",
    "#/ui/meter",
    "#/ui/notifications",
    "#/ui/progress",
    "#/ui/sound",
    "#/ui/spinner",
    "#/ui/theme",
    "#/ui/theme-toggle",
    "#/ui/toast",
  ],
  "data display": [
    "#/ui/avatar",
    "#/ui/code-block",
    "#/ui/description-list",
    "#/ui/diff",
    "#/ui/drag-and-drop-list",
    "#/ui/kbd",
    "#/ui/list",
    "#/ui/markdown",
    "#/ui/marker",
    "#/ui/pricing",
    "#/ui/stat-card",
    "#/ui/text-view",
    "#/ui/timeline",
    "#/ui/tree-view",
    "#/ui/virtual-list",
  ],
  "media & workspace": [
    "#/ui/attachment",
    "#/ui/audio-player",
    "#/ui/bubble",
    "#/ui/carousel",
    "#/ui/editor",
    "#/ui/image",
    "#/ui/message",
    "#/ui/message-scroller",
    "#/ui/pdf-viewer",
    "#/ui/qr-code",
    "#/ui/questionnaire",
    "#/ui/settings",
    "#/ui/video-player",
  ],
};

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

    for (const [batchName, batchRoutes] of Object.entries(UI_COMPONENT_BATCHES)) {
      test(`UI batch [${batchName}] has zero axe violations`, async ({ page }) => {
        await page.goto(`/${batchRoutes[0]}`, { waitUntil: "domcontentloaded" });
        await page.locator("main").first().waitFor({ state: "visible", timeout: 15_000 });

        const toggleName = theme === "light" ? /Switch to light theme/i : /Switch to dark theme/i;
        const themeBtn = page.getByRole("button", { name: toggleName });
        if ((await themeBtn.count()) > 0) {
          await themeBtn.first().click();
        }
        await page.evaluate((mode) => {
          document.documentElement.setAttribute("data-theme", mode);
          document.documentElement.classList.toggle("dark", mode === "dark");
        }, theme);

        const failures: Array<{ route: string; violations: unknown[] }> = [];
        const seenHeadings = new Set<string>();
        let previousHeading = "";
        for (const route of batchRoutes) {
          await page.evaluate((hash) => {
            window.location.hash = hash;
          }, route);
          await page.waitForFunction((expectedHash) => window.location.hash === expectedHash, route);
          await page.locator("main h1").first().waitFor({ state: "visible", timeout: 10_000 });
          if (previousHeading) {
            await page.waitForFunction(
              (prev) => {
                const h1 = document.querySelector("main h1");
                return Boolean(h1 && h1.textContent && h1.textContent.trim() !== prev);
              },
              previousHeading,
              { timeout: 10_000 },
            );
          }
          const currentHeading = ((await page.locator("main h1").first().textContent()) ?? "").trim();
          expect(currentHeading.length).toBeGreaterThan(0);
          seenHeadings.add(currentHeading);
          previousHeading = currentHeading;
          await page.waitForTimeout(100);

          let builder = new AxeBuilder({ page })
            .include("main")
            .withTags(WCAG_TAGS);
          for (const selector of EXTERNAL_DOCS_KIT_EXCLUDES) {
            builder = builder.exclude(selector);
          }
          const results = await builder.analyze();
          if (results.violations.length > 0) {
            failures.push({
              route,
              violations: results.violations.map((v) => ({
                id: v.id,
                impact: v.impact,
                nodes: v.nodes.slice(0, 5).map((n) => ({ target: n.target, summary: n.failureSummary })),
              })),
            });
          }
        }
        expect(seenHeadings.size).toBe(batchRoutes.length);
        expect(failures).toEqual([]);
      });
    }
  });
}
