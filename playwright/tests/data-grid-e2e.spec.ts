import { test, expect } from "@playwright/test";

test.describe("Data Grid interactive E2E parity (/#/data-grid)", () => {
  test("supports pagination, sorting, search, selection, keyboard nav, inline edit, and CSV export", async ({
    page,
  }) => {
    await page.goto("/#/data-grid", { waitUntil: "domcontentloaded" });

    const grid = page.getByRole("grid").first();
    await expect(grid).toBeVisible();
    await expect(grid).toHaveAttribute("aria-multiselectable", "true");

    // Pagination: 8 rows with page_size 4 -> 4 rows per page.
    const bodyRows = grid.locator('[data-slot="data-grid-body"] [role="row"]');
    await expect(bodyRows).toHaveCount(4);

    const nextBtn = page.locator('[data-slot="data-grid-pagination-next"]').first();
    const prevBtn = page.locator('[data-slot="data-grid-pagination-prev"]').first();
    await expect(nextBtn).toBeEnabled();
    await nextBtn.click();
    await expect(bodyRows.first()).toContainText("Elena Novak");
    await prevBtn.click();
    await expect(bodyRows.first()).toContainText("Alice Chen");

    // Sorting: click Member column header -> ascending (Alice), then descending (Hana).
    const memberHeader = grid.getByRole("columnheader", { name: /Member/i });
    await memberHeader.click();
    await expect(memberHeader).toHaveAttribute("aria-sort", "ascending");
    await expect(bodyRows.first()).toContainText("Alice Chen");

    await memberHeader.click();
    await expect(memberHeader).toHaveAttribute("aria-sort", "descending");
    await expect(bodyRows.first()).toContainText("Hana Sato");

    // Global search: filter to "Designer" -> only Alice Chen remains.
    const search = page.locator('[data-slot="data-grid-search"]').first();
    await search.fill("Designer");
    await expect(bodyRows).toHaveCount(1);
    await expect(bodyRows.first()).toContainText("Alice Chen");
    await search.fill("");
    await expect(bodyRows).toHaveCount(4);

    // Row selection: check first row -> aria-selected="true".
    const firstRow = bodyRows.first();
    const firstCheckbox = firstRow.locator('input[type="checkbox"]');
    await firstCheckbox.click();
    await expect(firstRow).toHaveAttribute("aria-selected", "true");

    // Keyboard roving navigation: click first editable cell, press ArrowDown.
    const firstEditableCell = firstRow.locator('[data-slot="data-grid-editable-cell"]').first();
    await firstEditableCell.click();
    await page.keyboard.press("ArrowDown");
    await expect(bodyRows.nth(1).locator('[data-kbd-focus="true"]')).toHaveCount(1);

    // Inline editing: double-click editable Member cell, rename, press Enter.
    await firstEditableCell.dblclick();
    const editor = page.locator('[data-slot="data-grid-cell-editor"]').first();
    await expect(editor).toBeVisible();
    await editor.fill("Hana Updated");
    await editor.press("Enter");
    await expect(page.locator("[data-grid-last-edit]").first()).toContainText("Hana Updated");

    // Export CSV button visible and enabled.
    const exportBtn = page.getByRole("button", { name: /Export CSV/i }).first();
    await expect(exportBtn).toBeVisible();
    await expect(exportBtn).toBeEnabled();
  });
});
