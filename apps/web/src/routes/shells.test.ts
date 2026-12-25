// Every page a signed-in person opens in the app is inside one of the two shells, the app's
// ((app)/+layout.svelte) or Cloud Admin's ((cloud)/+layout.svelte), so it has their navigation
// (POA&M 195: /account/address had none). Only the pages someone opens before or beside the app
// stand alone: the landing, the claim, sign-up, the password reset, the welcome of a customer the
// team added, connecting a client, an AI app's approval screen and moving a guest account in.

import { describe, expect, it } from "vitest";

const pages = Object.keys(import.meta.glob("./**/+page.svelte")).sort();

const ALONE = [
  "./+page.svelte",
  "./account/move-guest/+page.svelte",
  "./claim/+page.svelte",
  "./connect/+page.svelte",
  "./join/+page.svelte",
  "./oauth/authorize/+page.svelte",
  "./reset/+page.svelte",
  "./signup/+page.svelte",
];

describe("the shells", () => {
  it("hold every page but the few someone opens before or beside the app", () => {
    const outside = pages.filter((page) => !page.startsWith("./(app)/") && !page.startsWith("./(cloud)/"));
    expect(outside).toEqual(ALONE);
  });

  it("hold the person's own address page in the app's shell, as the app's other pages", () => {
    expect(pages).toContain("./(app)/account/address/+page.svelte");
  });
});
