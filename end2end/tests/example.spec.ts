import { test, expect } from "@playwright/test";

test("home page shows the name and the photos open in the viewer", async ({ page }) => {
  await page.goto("http://localhost:3000/");

  await expect(page).toHaveTitle("Aaron Karras");
  await expect(page.locator("h1")).toContainText("Karras");

  await page.getByRole("link", { name: "Get closer to that truck" }).click();
  await expect(page).toHaveURL(/salt-truck/);
  // the plain image is hidden once the viewer has drawn a frame
  await expect(page.locator(".viewer-stage > img")).toBeHidden();
});
