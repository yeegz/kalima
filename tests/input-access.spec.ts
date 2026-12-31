import { test, expect, type Page } from "@playwright/test";
import { needsHarness } from "./harness";

/**
 * Control of other apps on macOS 27.3, where it is for every app, some or
 * none, and no box asks for it (harness/main.ts, `?input=`).
 */
const open = async (page: Page, query: string) => {
  await page.setViewportSize({ width: 760, height: 620 });
  needsHarness();
  await page.goto(`/harness/index.html?${query}`);
};
const calls = (page: Page, name: string) =>
  page.evaluate(
    (n) =>
      (window as unknown as { __ipcLog: string[] }).__ipcLog.filter((c) =>
        c.includes(n),
      ).length,
    name,
  );
const macSays = (page: Page, access: "full" | "chosen" | "none") =>
  page.evaluate((a) => {
    (window as unknown as { __input: string }).__input = a;
  }, access);
const footer = (page: Page, name: string) =>
  page.locator("footer").getByRole("button", { name, exact: true });
const row = (page: Page) => page.locator(".permission-card").nth(1);

test("setup opens the settings, spells out the way and sees the yes", async ({
  page,
}) => {
  await open(page, "onboard=1&access=allowed&noperm=1&input=none");
  await page.locator("footer .btn.primary").click();
  await expect(page.locator(".override-steps")).toHaveCount(0);
  await row(page).getByRole("button", { name: "Allow" }).click();
  // No box: macOS 27.3 shows none.
  await expect
    .poll(() => calls(page, "open_accessibility_privacy_settings"))
    .toBe(1);
  expect(await calls(page, "request_accessibility_permission")).toBe(0);
  const steps = page.locator(".override-steps li");
  await expect(steps).toHaveCount(3);
  await expect(steps.nth(1)).toContainText("Override System Protections");
  // Coming back without it keeps the way there.
  await page.evaluate(() => window.dispatchEvent(new Event("focus")));
  await expect(steps).toHaveCount(3);
  await expect(page.locator(".permission-help")).not.toContainText("restart");

  await macSays(page, "full");
  await expect(row(page)).toContainText("Allowed");
  await expect(steps).toHaveCount(0);
  await expect(footer(page, "Continue")).toBeEnabled();
  expect(await calls(page, "initialize_shortcuts")).toBeGreaterThan(0);
});

test("setup goes on without it, and says what that costs", async ({ page }) => {
  await open(page, "onboard=1&access=allowed&noperm=1&input=none");
  await page.locator("footer .btn.primary").click();
  await expect(page.locator(".footer-hint")).toHaveText(
    "Without it, your words are copied, ready to paste.",
  );
  await footer(page, "Continue without it").click();
  // The keys to practise are ones that work.
  await expect(page.locator("body")).toContainText("⌥ Space");
});

test("without the microphone nothing can be skipped", async ({ page }) => {
  await open(page, "onboard=1&access=not_asked&noperm=1&input=none");
  await page.locator("footer .btn.primary").click();
  await expect(footer(page, "Continue")).toBeDisabled();
  await expect(footer(page, "Continue without it")).toHaveCount(0);
  await expect(page.locator(".footer-hint")).toHaveText(
    "Allow the microphone to continue",
  );
});

test("only some apps is no yes, but no dead end either", async ({ page }) => {
  await open(page, "onboard=1&access=allowed&noperm=1&input=chosen");
  await page.locator("footer .btn.primary").click();
  await expect(row(page)).not.toContainText("Allowed");
  await expect(
    row(page).getByRole("button", { name: "Open settings" }),
  ).toBeVisible();
  await expect(page.locator(".override-steps")).toContainText(
    "You chose some apps",
  );
  await expect(page.locator(".footer-hint")).toContainText("In other apps");
  await expect(footer(page, "Continue")).toBeEnabled();
});

test("a returning user is asked once, not at every start", async ({ page }) => {
  await open(page, "input=none");
  await expect(row(page)).toBeVisible();
  await footer(page, "Continue without it").click();
  await expect(page.locator("footer.onboarding-footer")).toHaveCount(0);
  await page.reload();
  await expect(page.locator(".pagetitle").first()).toBeVisible();
  await expect(page.locator(".permission-card")).toHaveCount(0);
  await expect(page.locator(".home-strip")).toHaveCount(0);

  // Allowed and taken away again: that is worth asking about.
  await macSays(page, "full");
  await page.evaluate(() => window.dispatchEvent(new Event("focus")));
  await page.waitForTimeout(100);
  await macSays(page, "none");
  await page.evaluate(() => window.dispatchEvent(new Event("focus")));
  const strip = page.locator(".home-strip");
  await expect(strip).toContainText("can't paste");
  await strip.getByRole("button", { name: "Open settings" }).click();
  await expect
    .poll(() => calls(page, "open_accessibility_privacy_settings"))
    .toBe(1);
});

test("having chosen some apps starts Kalima as usual", async ({ page }) => {
  await open(page, "input=chosen");
  await expect(page.locator(".pagetitle").first()).toBeVisible();
  await expect(page.locator(".permission-card")).toHaveCount(0);
  await expect(page.locator(".home-strip")).toHaveCount(0);
});

test("an earlier macOS asks the way it always did", async ({ page }) => {
  await open(page, "onboard=1&access=allowed&noperm=1");
  await page.locator("footer .btn.primary").click();
  await expect(page.locator(".footer-hint")).toHaveText(
    "The first two are needed",
  );
  await expect(footer(page, "Continue")).toBeDisabled();
  await row(page).getByRole("button", { name: "Allow" }).click();
  await expect
    .poll(() => calls(page, "request_accessibility_permission"))
    .toBe(1);
  expect(await calls(page, "open_accessibility_privacy_settings")).toBe(0);
  await expect(page.locator(".override-steps")).toHaveCount(0);
});

test("Settings say what is allowed and lead back", async ({ page }) => {
  await open(page, "input=chosen");
  await page
    .getByRole("button", { name: "Settings", exact: true })
    .first()
    .click();
  const talk = page.locator('[data-row="hold"]');
  // The saved key stays, with the one that works for now.
  await expect(talk.locator(".key")).toHaveText(["fn"]);
  await expect(talk).toContainText("⌥ Space");

  await page
    .getByRole("button", { name: "Pasting", exact: true })
    .first()
    .click();
  const access = page.locator('[data-row="access"]');
  await expect(access).toContainText("On for the apps you chose.");
  await access.getByRole("button", { name: "Open settings" }).click();
  await expect
    .poll(() => calls(page, "open_accessibility_privacy_settings"))
    .toBe(1);
  await expect(access.locator("li")).toHaveCount(3);
  await macSays(page, "full");
  await page.evaluate(() => window.dispatchEvent(new Event("focus")));
  await expect(access).toContainText("On for every app.");
  await expect(access.locator("li")).toHaveCount(0);
});

test("without every app, new keys are caught by the window", async ({
  page,
}) => {
  await open(page, "input=chosen");
  await page
    .getByRole("button", { name: "Settings", exact: true })
    .first()
    .click();
  const talk = page.locator('[data-row="hold"]');
  await talk.getByRole("button", { name: "Change" }).click();
  await expect(talk.locator(".recbox")).toBeVisible();
  expect(await calls(page, "start_handy_keys_recording")).toBe(0);
  await page.keyboard.press("Control+Shift+d");
  await expect.poll(() => calls(page, "change_binding")).toBe(1);
});
