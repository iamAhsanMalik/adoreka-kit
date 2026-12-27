import { test, expect } from "@playwright/test";

test.describe("Upstream 32-primitive WAI-ARIA & keyboard parity (#/harness)", () => {
  test.beforeEach(async ({ page }) => {
    await page.goto("/#/harness", { waitUntil: "domcontentloaded" });
    await page.locator("#harness-root").waitFor({ state: "visible", timeout: 15_000 });
  });

  test("controls, disclosures, tabs, radios, toggles, and toolbar", async ({ page }) => {
    // Accordion
    const accordion = page.getByTestId("harness-accordion");
    const accBtn = accordion.locator("button").first();
    await expect(accBtn).toHaveAttribute("aria-expanded", "false");
    await accBtn.click();
    await expect(accBtn).toHaveAttribute("aria-expanded", "true");
    await expect(accordion.getByText("Panel One")).toBeVisible();

    // Avatar
    await expect(page.getByTestId("harness-avatar").getByText("AL")).toBeVisible();

    // Checkbox
    const checkbox = page.getByTestId("harness-checkbox").getByRole("checkbox");
    await expect(checkbox).toHaveAttribute("aria-checked", "false");
    await checkbox.click();
    await expect(checkbox).toHaveAttribute("aria-checked", "true");

    // Collapsible
    const collapsible = page.getByTestId("harness-collapsible");
    const colBtn = collapsible.locator("button").first();
    await colBtn.click();
    await expect(colBtn).toHaveAttribute("aria-expanded", "true");

    // Input
    const input = page.getByTestId("harness-input").locator("input");
    await input.fill("hello");
    await expect(input).toHaveValue("hello");

    // Radio group: real DOM focus + auto-select on ArrowDown
    const radios = page.getByTestId("harness-radio-group").getByRole("radio");
    await expect(radios.first()).toHaveAttribute("aria-checked", "true");
    await radios.first().focus();
    await page.keyboard.press("ArrowDown");
    await expect(radios.nth(1)).toBeFocused();
    await expect(radios.nth(1)).toHaveAttribute("aria-checked", "true");

    // Slider
    await expect(page.getByTestId("harness-slider").getByRole("slider")).toBeVisible();

    // Switch
    const sw = page.getByTestId("harness-switch").getByRole("switch");
    await expect(sw).toHaveAttribute("aria-checked", "false");
    await sw.click();
    await expect(sw).toHaveAttribute("aria-checked", "true");

    // Tabs: roving DOM focus via ArrowRight + click activation
    const tabs = page.getByTestId("harness-tabs");
    const tab1 = tabs.getByRole("tab", { name: "Tab 1" });
    const tab2 = tabs.getByRole("tab", { name: "Tab 2" });
    await tab1.focus();
    await page.keyboard.press("ArrowRight");
    await expect(tab2).toBeFocused();
    await tab2.click();
    await expect(tab2).toHaveAttribute("aria-selected", "true");
    await expect(tabs.getByText("Second panel")).toBeVisible();

    // Toggle & Toggle group
    const toggle = page.getByTestId("harness-toggle").locator("button");
    await expect(toggle).toHaveAttribute("aria-pressed", "false");
    await toggle.click();
    await expect(toggle).toHaveAttribute("aria-pressed", "true");

    const tg = page.getByTestId("harness-toggle-group").locator("button").first();
    await tg.click();
    await expect(tg).toHaveAttribute("aria-pressed", "true");

    // Toolbar: real roving DOM focus via ArrowRight
    const toolbarBtns = page.getByTestId("harness-toolbar").getByRole("toolbar").locator("button");
    await expect(page.getByTestId("harness-toolbar").getByRole("toolbar")).toBeVisible();
    await toolbarBtns.first().focus();
    await page.keyboard.press("ArrowRight");
    await expect(toolbarBtns.nth(1)).toBeFocused();
  });

  test("calendar, color picker, combobox, select, and tag group", async ({ page }) => {
    await expect(page.getByTestId("harness-calendar").getByRole("grid")).toBeVisible();
    await expect(page.getByTestId("harness-color-picker").locator('[data-slot="color-swatch"]')).toBeVisible();

    const combo = page.getByTestId("harness-combobox").getByRole("combobox");
    await combo.fill("Dio");
    await expect(page.getByTestId("harness-combobox").getByRole("option", { name: "Dioxus" })).toBeVisible();
    await combo.press("Enter");
    await expect(page.getByTestId("harness-combobox").getByRole("listbox")).toBeHidden();

    const selectTrigger = page.getByTestId("harness-select").locator("button").first();
    await selectTrigger.click();
    await expect(page.getByTestId("harness-select").getByRole("listbox")).toBeVisible();

    await expect(page.getByTestId("harness-tag-group").locator('[data-slot="tag-group-list"]')).toBeVisible();
  });

  test("overlays, menus, navigation, toast, dnd list, and virtual list", async ({ page }) => {
    // Alert Dialog
    await page.getByTestId("harness-alert-dialog").getByRole("button", { name: "Open Alert Dialog" }).click();
    await expect(page.getByRole("alertdialog")).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(page.getByRole("alertdialog")).toBeHidden();

    // Dialog: focus stays trapped on Tab, closes on Escape
    await page.getByTestId("harness-dialog").getByRole("button", { name: "Open Dialog" }).click();
    const dlg = page.getByRole("dialog", { name: "Settings Dialog" });
    await expect(dlg).toBeVisible();
    await page.keyboard.press("Tab");
    const focusInsideDialog = await dlg.evaluate((el) => el.contains(document.activeElement));
    expect(focusInsideDialog).toBe(true);
    await page.keyboard.press("Escape");
    await expect(dlg).toBeHidden();

    // Drawer / Sheet
    await page.getByTestId("harness-drawer").getByRole("button", { name: "Open Sheet" }).click();
    await expect(page.getByRole("dialog", { name: "Drawer Sheet" })).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(page.getByRole("dialog", { name: "Drawer Sheet" })).toBeHidden();

    // Popover
    await page.getByTestId("harness-popover").getByRole("button", { name: "Open Popover" }).click();
    await expect(page.getByTestId("harness-popover").getByText("Popover details.")).toBeVisible();
    await page.keyboard.press("Escape");

    // Tooltip & HoverCard
    const tipTrigger = page.getByTestId("harness-tooltip").locator("button").first();
    await tipTrigger.focus();
    await expect(page.getByTestId("harness-tooltip").getByRole("tooltip")).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(page.getByTestId("harness-hover-card")).toBeVisible();

    // Menus & Navigation
    const menuTrigger = page.getByTestId("harness-dropdown-menu").getByRole("button", { name: "Actions Menu" });
    await menuTrigger.click();
    await expect(menuTrigger).toHaveAttribute("aria-expanded", "true");
    await expect(page.getByTestId("harness-dropdown-menu").getByRole("menuitem", { name: "Edit" })).toBeVisible();
    await page.keyboard.press("Escape");

    await expect(page.getByTestId("harness-context-menu")).toBeVisible();
    await expect(page.getByTestId("harness-menubar").getByRole("menubar")).toBeVisible();
    await expect(page.getByTestId("harness-navbar")).toBeVisible();
    await expect(page.getByTestId("harness-sidebar").getByRole("navigation")).toBeVisible();

    // Toast, DnD List & Virtual List (with live scroll windowing)
    await expect(page.getByTestId("harness-toast").getByText("Changes persisted.")).toBeVisible();
    await expect(page.getByTestId("harness-dnd-list").getByText("Alpha")).toBeVisible();
    const vlist = page.getByTestId("harness-virtual-list").locator('[data-slot="virtual-list"]');
    await expect(vlist.getByText("Virtual Row 0")).toBeVisible();
    await vlist.evaluate((el) => {
      el.scrollTop = 400;
      el.dispatchEvent(new Event("scroll"));
    });
    await expect(vlist.getByText("Virtual Row 10")).toBeVisible();
  });
});
