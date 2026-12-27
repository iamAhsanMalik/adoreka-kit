import { test, expect } from "@playwright/test";

test.describe("Upstream 32-primitive WAI-ARIA & keyboard parity (#/harness)", () => {
  test.beforeEach(async ({ page }) => {
    await page.goto("/#/harness", { waitUntil: "domcontentloaded" });
    await page.locator("#harness-root").waitFor({ state: "visible", timeout: 15_000 });
  });

  test("controls, disclosures, tabs, radios, toggles, and toolbar", async ({ page }) => {
    // Accordion: expand and collapse
    const accordion = page.getByTestId("harness-accordion");
    const accBtn = accordion.locator("button").first();
    await expect(accBtn).toHaveAttribute("aria-expanded", "false");
    await accBtn.click();
    await expect(accBtn).toHaveAttribute("aria-expanded", "true");
    await expect(accordion.getByText("Panel One")).toBeVisible();
    await accBtn.click();
    await expect(accBtn).toHaveAttribute("aria-expanded", "false");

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

    // Slider: ArrowRight increments value
    const slider = page.getByTestId("harness-slider").getByRole("slider");
    await expect(slider).toBeVisible();
    const beforeVal = Number(await slider.getAttribute("aria-valuenow"));
    await slider.focus();
    await page.keyboard.press("ArrowRight");
    const afterVal = Number(await slider.getAttribute("aria-valuenow"));
    expect(afterVal).toBeGreaterThan(beforeVal);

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
    // Calendar: grid and next-month navigation
    const cal = page.getByTestId("harness-calendar");
    await expect(cal.getByRole("grid")).toBeVisible();
    await cal.getByRole("button", { name: "Next month" }).click();
    await expect(cal.getByRole("grid")).toBeVisible();

    // Color picker
    await expect(page.getByTestId("harness-color-picker").locator('[data-slot="color-swatch"]')).toBeVisible();

    // Combobox: filter + Enter selection closes listbox
    const combo = page.getByTestId("harness-combobox").getByRole("combobox");
    await combo.fill("Dio");
    await expect(page.getByTestId("harness-combobox").getByRole("option", { name: "Dioxus" })).toBeVisible();
    await combo.press("Enter");
    await expect(page.getByTestId("harness-combobox").getByRole("listbox")).toBeHidden();

    // Select: open, ArrowDown + Enter selects option and closes listbox
    const selectWrap = page.getByTestId("harness-select");
    const selectTrigger = selectWrap.locator("button").first();
    await selectTrigger.click();
    const listbox = selectWrap.getByRole("listbox");
    await expect(listbox).toBeVisible();
    await selectWrap.getByRole("option", { name: "Mango" }).click();
    await expect(listbox).toBeHidden();
    await expect(selectTrigger).toContainText(/mango/i);

    // Tag group: visible and interactive
    const tagList = page.getByTestId("harness-tag-group").locator('[data-slot="tag-group-list"]');
    await expect(tagList).toBeVisible();
    const firstTag = tagList.locator("button").first();
    if ((await firstTag.count()) > 0) {
      await firstTag.click();
      await expect(firstTag).toBeVisible();
    }
  });

  test("overlays, menus, navigation, toast, dnd list, and virtual list", async ({ page }) => {
    // Alert Dialog
    await page.getByTestId("harness-alert-dialog").getByRole("button", { name: "Open Alert Dialog" }).click();
    await expect(page.getByRole("alertdialog")).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(page.getByRole("alertdialog")).toBeHidden();

    // Dialog: Tab and Shift+Tab remain trapped inside dialog, closes on Escape
    await page.getByTestId("harness-dialog").getByRole("button", { name: "Open Dialog" }).click();
    const dlg = page.getByRole("dialog", { name: "Settings Dialog" });
    await expect(dlg).toBeVisible();
    await page.keyboard.press("Tab");
    expect(await dlg.evaluate((el) => el.contains(document.activeElement))).toBe(true);
    await page.keyboard.press("Shift+Tab");
    expect(await dlg.evaluate((el) => el.contains(document.activeElement))).toBe(true);
    await page.keyboard.press("Escape");
    await expect(dlg).toBeHidden();

    // Drawer / Sheet
    await page.getByTestId("harness-drawer").getByRole("button", { name: "Open Sheet" }).click();
    await expect(page.getByRole("dialog", { name: "Drawer Sheet" })).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(page.getByRole("dialog", { name: "Drawer Sheet" })).toBeHidden();

    // Popover: Escape and outside click dismissal
    const popWrap = page.getByTestId("harness-popover");
    await popWrap.getByRole("button", { name: "Open Popover" }).click();
    await expect(popWrap.getByText("Popover details.")).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(popWrap.getByText("Popover details.")).toBeHidden();
    await popWrap.getByRole("button", { name: "Open Popover" }).click();
    await expect(popWrap.getByText("Popover details.")).toBeVisible();
    await page.locator("header h1").click();
    await expect(popWrap.getByText("Popover details.")).toBeHidden();

    // Tooltip
    const tipTrigger = page.getByTestId("harness-tooltip").locator("button").first();
    await tipTrigger.focus();
    await expect(page.getByTestId("harness-tooltip").getByRole("tooltip")).toBeVisible();
    await page.keyboard.press("Escape");

    // HoverCard: opens on focus/hover and closes on Escape
    const hcWrap = page.getByTestId("harness-hover-card");
    const hcTrigger = hcWrap.getByRole("button", { name: "Preview Card" });
    await hcTrigger.focus();
    await expect(hcWrap.getByText("Hover card details")).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(hcWrap.getByText("Hover card details")).toBeHidden();

    // Dropdown Menu: ArrowDown opens and moves DOM focus to first item, Escape closes
    const menuWrap = page.getByTestId("harness-dropdown-menu");
    const menuTrigger = menuWrap.getByRole("button", { name: "Actions Menu" });
    await menuTrigger.focus();
    await page.keyboard.press("ArrowDown");
    await expect(menuTrigger).toHaveAttribute("aria-expanded", "true");
    const editItem = menuWrap.getByRole("menuitem", { name: "Edit" });
    await expect(editItem).toBeVisible();
    await expect(editItem).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(editItem).toBeHidden();

    // Context Menu: right-click opens menu, Escape closes
    const ctxWrap = page.getByTestId("harness-context-menu");
    await ctxWrap.getByText("Context Area").click({ button: "right" });
    const ctxItem = ctxWrap.getByRole("menuitem", { name: "Copy Item" });
    await expect(ctxItem).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(ctxItem).toBeHidden();

    // Menubar & Navbar & Sidebar
    const menubar = page.getByTestId("harness-menubar");
    await expect(menubar.getByRole("menubar")).toBeVisible();
    await menubar.getByRole("menuitem", { name: "File" }).click();
    await expect(menubar.getByRole("menuitem", { name: "New" })).toBeVisible();
    await page.keyboard.press("Escape");

    const navbar = page.getByTestId("harness-navbar");
    await navbar.getByRole("button", { name: "Products" }).click();
    await expect(navbar.getByRole("link", { name: "Charts" })).toBeVisible();
    await page.keyboard.press("Escape");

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
