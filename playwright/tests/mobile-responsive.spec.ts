import { test, expect } from "@playwright/test";

const MOBILE_ROUTES = [
  "#/ui",
  "#/ui/settings",
  "#/ui/app-shell",
  "#/ui/audio-player",
  "#/ui/stepper",
  "#/ui/resizable",
  "#/ui/sidebar-frame",
  "#/ui/color-picker",
  "#/ui/pdf-viewer",
  "#/ui/video-player",
  "#/ui/qr-code",
  "#/ui/diff",
  "#/ui/dialog",
  "#/ui/drawer",
  "#/data-grid",
  "#/charts",
  "#/charts/studio",
];

test.describe("Mobile responsiveness (390x844)", () => {
  test.use({ viewport: { width: 390, height: 844 } });

  for (const route of MOBILE_ROUTES) {
    test(`${route} has no horizontal page overflow`, async ({ page }) => {
      await page.goto(`/${route}`, { waitUntil: "domcontentloaded" });
      await page.locator("main").first().waitFor({ state: "visible", timeout: 15_000 });
      await page.waitForTimeout(150);

      const overflow = await page.evaluate(() => ({
        scrollWidth: document.documentElement.scrollWidth,
        innerWidth: window.innerWidth,
      }));
      expect(overflow.scrollWidth).toBeLessThanOrEqual(overflow.innerWidth + 2);
    });
  }
});
