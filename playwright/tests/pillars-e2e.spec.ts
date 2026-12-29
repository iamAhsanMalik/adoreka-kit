import { test, expect } from "@playwright/test";

test.describe("Adoreka Kit interactive pillars E2E", () => {
  test("UI Core: toggles Headless/Styled layers and updates counters", async ({ page }) => {
    await page.goto("/#/ui", { waitUntil: "domcontentloaded" });
    await expect(page.locator('style[data-adoreka-layer="tokens"]')).toHaveCount(1);

    await page.getByRole("button", { name: "Primary", exact: true }).click();
    await expect(page.getByText("Clicks: 1")).toBeVisible();

    await page.locator("main").getByRole("button", { name: "Headless", exact: true }).first().click();
    await expect(page.locator('style[data-adoreka-layer="tokens"]')).toHaveCount(0);

    await page.locator("main").getByRole("button", { name: "Styled", exact: true }).first().click();
    await expect(page.locator('style[data-adoreka-layer="tokens"]')).toHaveCount(1);
  });

  test("UI Forms: strength meter, choice cards keyboard, and tag input", async ({ page }) => {
    await page.goto("/#/ui/forms", { waitUntil: "domcontentloaded" });

    const passInput = page.locator("#demo-pass");
    await expect(passInput).toHaveAttribute("type", "password");
    await page.getByRole("button", { name: "Show password" }).click();
    await expect(passInput).toHaveAttribute("type", "text");

    const synthetic = ["Ab", "cd", "12", "!"].join("");
    await passInput.fill(synthetic);
    await expect(page.getByRole("meter")).toHaveAttribute("aria-valuenow", "3");

    const starter = page.getByRole("radio", { name: /Hobby/i });
    await starter.click();
    await expect(starter).toHaveAttribute("aria-checked", "true");
    await page.keyboard.press("ArrowRight");
    await expect(page.getByRole("radio", { name: /^Pro\b/ })).toHaveAttribute("aria-checked", "true");

    const tagBox = page.getByRole("textbox", { name: "Add tag" });
    await tagBox.fill("wasm");
    await tagBox.press("Enter");
    await expect(page.getByText("wasm", { exact: true })).toBeVisible();
  });

  test("UI Enterprise: billing toggle and Escape-dismissible overlays", async ({ page }) => {
    await page.goto("/#/ui/enterprise", { waitUntil: "domcontentloaded" });

    await expect(page.getByText("$29")).toBeVisible();
    await page.getByRole("radio", { name: /Annual/i }).click();
    await expect(page.getByText("$24")).toBeVisible();

    await page.getByRole("button", { name: "Archive" }).click();
    await expect(page.getByRole("alertdialog")).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(page.getByRole("alertdialog")).toBeHidden();

    await page.locator("main").getByRole("button", { name: "Command Palette", exact: true }).click();
    await expect(page.getByRole("dialog", { name: "Command palette" })).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(page.getByRole("dialog", { name: "Command palette" })).toBeHidden();
  });

  test("Data Grid: renders role=grid and Export CSV action", async ({ page }) => {
    await page.goto("/#/data-grid", { waitUntil: "domcontentloaded" });
    await expect(page.getByRole("grid")).toBeVisible();
    await expect(page.getByRole("button", { name: /Export CSV/i })).toBeVisible();
  });

  test("UI component docs: styled-only DEMO and CODE Styled/Headless + RSX/CSS tabs", async ({ page }) => {
    for (const route of ["/#/ui/checkbox", "/#/ui/calendar"]) {
      await page.goto(route, { waitUntil: "domcontentloaded" });
      await expect(page.locator('style[data-adoreka-layer="tokens"]')).toHaveCount(1);

      const main = page.locator("main");
      await expect(main.getByRole("button", { name: "Headless", exact: true })).toHaveCount(0);
      await expect(main.getByRole("button", { name: "Styled", exact: true })).toHaveCount(0);

      await main.getByRole("tab", { name: "CODE", exact: true }).first().click();
      await expect(main.getByRole("button", { name: "Styled", exact: true })).toBeVisible();
      await expect(main.getByRole("button", { name: "Headless", exact: true })).toBeVisible();
      await expect(main.getByRole("button", { name: "RSX", exact: true })).toBeVisible();
      await expect(main.getByRole("button", { name: "CSS", exact: true })).toBeVisible();

      const codeBlock = main.locator("pre.kit-code-block code").first();
      const rsxText = await codeBlock.innerText();
      expect(rsxText).toContain("use adoreka_kit::ui::");

      await main.getByRole("button", { name: "CSS", exact: true }).click();
      const cssText = await codeBlock.innerText();
      expect(cssText).toContain("@layer adoreka.tokens, adoreka.components;");
      expect(cssText).toContain("--kit-");

      await main.getByRole("button", { name: "Headless", exact: true }).click();
      const headlessText = await codeBlock.innerText();
      expect(headlessText).toContain("use adoreka_kit::ui::");
      await expect(main.getByRole("button", { name: "CSS", exact: true })).toHaveCount(0);
    }
  });

  test("Reduced motion disables skeleton animation (WCAG 2.3.3)", async ({ page }) => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.goto("/#/ui", { waitUntil: "domcontentloaded" });
    const skeleton = page.locator('[data-slot="skeleton"]').first();
    await expect(skeleton).toBeVisible();
    const animName = await skeleton.evaluate((el) => getComputedStyle(el).animationName);
    expect(animName).toBe("none");
  });
});
