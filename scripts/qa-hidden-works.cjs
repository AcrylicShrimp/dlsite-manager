// Run with a local Storybook server and Playwright, as in qa-name-language-settings.cjs.
const assert = require("node:assert/strict");
const { chromium, webkit } = require(process.env.PLAYWRIGHT_MODULE_PATH || "playwright");
const base = process.env.STORYBOOK_URL || "http://localhost:6006";
const url = base + "/iframe.html?id=app-production-workspace--interactive&viewMode=story";

async function check(engine) {
  const browser = await engine.launch();
  const page = await browser.newPage({ viewport: { width: 800, height: 600 } });
  const errors = [];
  page.on("pageerror", (err) => errors.push(err.message));
  page.setDefaultTimeout(10000);
  const button = (name) => page.getByRole("button", { name, exact: true });
  const action = (name) => page.getByRole("menuitem", { name, exact: true });
  const card = page.locator(".product-card").first();
  const search = page.getByLabel("Search library", { exact: true });
  const waitFor = (text) => page.getByText(text, { exact: true }).waitFor();
  try {
    await page.goto(url);
    await waitFor("Page 1 of 3");
    await card.click({ button: "right" });
    const menu = page.getByRole("menu");
    const id = (await menu.getAttribute("aria-label")).split(" ").at(-1);
    assert.match(id, /^RJ\d+$/);
    await page.keyboard.press("Escape");
    await menu.waitFor({ state: "hidden" });
    await card.click({ button: "right" });
    await page.keyboard.press("ArrowDown");
    assert.ok(await action("Hide work").evaluate((node) => document.activeElement === node));
    await page.keyboard.press("Enter");
    await waitFor("1-100 of 215 products");
    await search.fill(id);
    await search.press("Enter");
    await waitFor("No products");
    await search.fill("is:hidden " + id);
    await search.press("Enter");
    await waitFor("1-1 of 1 product");
    assert.equal(await button("Hidden").getAttribute("aria-pressed"), "true");
    assert.ok(await button("Bulk Download").isDisabled());
    await card.locator("button").first().click();
    await button("Unhide work").click();
    await waitFor("No hidden works found");
    await button("Visible").click();
    await waitFor("1-1 of 1 product");
    await card.locator("button").first().click();
    await button("Hide work").click();
    await waitFor("No products");
    await button("Hidden").click();
    await card.click({ button: "right" });
    await action("Unhide work").click();
    await waitFor("No hidden works found");
    await button("Reset filters").click();
    await waitFor("1-100 of 216 products");
    assert.equal(await button("Visible").getAttribute("aria-pressed"), "true");
    assert.ok(await button("Bulk Download").isEnabled());
    // A failed write must leave the work available and allow another attempt.
    await page.evaluate(() => {
      const ipc = window.__TAURI_INTERNALS__;
      const invoke = ipc.invoke;
      ipc.invoke = (command, ...args) => {
        if (command === "set_product_hidden") {
          ipc.invoke = invoke;
          return Promise.reject("Failed to save visibility");
        }
        return invoke.call(ipc, command, ...args);
      };
    });
    await card.click({ button: "right" });
    await action("Hide work").click();
    await waitFor("Failed to save visibility");
    await waitFor("1-100 of 216 products");
    await card.click({ button: "right" });
    await action("Hide work").click();
    await waitFor("1-100 of 215 products");
    assert.deepEqual(errors, []);
    console.log(engine.name(), "PASS hide, search, restore, details, reset and bulk visibility");
  } catch (error) {
    console.error(errors, (await page.locator("body").innerText()).slice(0, 380));
    throw error;
  } finally {
    await browser.close();
  }
}

(async () => {
  await check(chromium);
  await check(webkit);
})().catch((err) => {
  console.error(err);
  process.exitCode = 1;
});
