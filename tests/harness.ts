import { existsSync } from "fs";
import { fileURLToPath } from "url";
import { test } from "@playwright/test";

const page = fileURLToPath(new URL("../harness/index.html", import.meta.url));

/**
 * Skips a test where the harness isn't. It runs the app on made-up answers and
 * on data from the computer it was made on, so it isn't in the repository.
 */
export const needsHarness = () =>
  test.skip(!existsSync(page), "needs harness/, which isn't in the repository");
