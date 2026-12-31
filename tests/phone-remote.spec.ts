import { expect, test, type Page } from "@playwright/test";
import { needsHarness } from "./harness";

/** A phone as the open script's remote (harness/main.ts, `?reading=1`). */
const open = async (page: Page, query = "reading=1") => {
  needsHarness();
  await page.goto(`/harness/index.html?${query}`);
  await page.getByRole("button", { name: "Scripts", exact: true }).click();
  return page.locator(".k-sc-remote");
};
const phone = (page: Page, now: { connected?: boolean; running?: boolean }) =>
  page.evaluate((now) => {
    Object.assign((window as unknown as { __remote: object }).__remote, now);
  }, now);

test("without an open script it can't be turned on, and says why", async ({
  page,
}) => {
  const row = await open(page, "");
  await expect(row.getByRole("switch")).toBeDisabled();
  await expect(row).toContainText("Start reading a script first");
});

test("the code goes once a phone is there, and Disconnect forgets it", async ({
  page,
}) => {
  const row = await open(page);
  const code = row.getByRole("img", { name: "Code for your phone" });
  await row.getByRole("switch").click();
  await expect(code).toBeInViewport({ ratio: 1 });
  await expect(row.locator("li")).toHaveCount(3);

  await phone(page, { connected: true });
  await expect(row).toContainText("Phone connected");
  await expect(code).toHaveCount(0);

  await row.getByRole("button", { name: "Disconnect" }).click();
  await expect(row.getByRole("switch")).not.toBeChecked();
  await expect(row).toContainText("needs a new code");
  await expect(row.locator(".k-sc-phone")).toHaveCount(0);
  expect(
    await page.evaluate(
      () => (window as unknown as { __remote: unknown }).__remote,
    ),
  ).toBeNull();
});

test("a remote that stopped by itself says so", async ({ page }) => {
  const row = await open(page);
  await row.getByRole("switch").click();
  await expect(row.locator("li")).toHaveCount(3);
  await phone(page, { running: false });
  await expect(row.getByRole("switch")).not.toBeChecked();
  await expect(row).toContainText("The remote has stopped");
});
