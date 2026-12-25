// Every page a signed-in person opens in the app is inside one of the two shells, the app's
// ((space)/+layout.svelte) or Cloud Admin's ((ops)/+layout.svelte), so it has their navigation
// (POA&M 195: /account/address had none). Only the pages someone opens before or beside the app
// stand alone: the landing, the claim, sign-up, the password reset, the welcome of a customer the
// team added, connecting a client, an AI app's approval screen and moving a guest account in.

import { describe, expect, it } from "vitest";

const pages = Object.keys(import.meta.glob("./**/+page.svelte")).sort();

const ALONE = [
  "./(access)/account/move-guest/+page.svelte",
  "./(access)/claim/+page.svelte",
  "./(access)/connect/+page.svelte",
  "./(access)/join/+page.svelte",
  "./(access)/oauth/authorize/+page.svelte",
  "./(access)/reset/+page.svelte",
  "./(access)/signup/+page.svelte",
  "./+page.svelte",
];

describe("the shells", () => {
  it("hold every page but the few someone opens before or beside the app", () => {
    const outside = pages.filter((page) => !page.startsWith("./(space)/") && !page.startsWith("./(ops)/"));
    expect(outside).toEqual(ALONE);
  });

  it("hold the person's own address page in the app's shell, as the app's other pages", () => {
    expect(pages).toContain("./(space)/account/address/+page.svelte");
  });
});
