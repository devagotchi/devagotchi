// The deploy view's entry: one self-contained page (vite.views.config.ts makes it one file), in
// the product's tokens and base styles, mounting DeployPage.

import "#coldlight/tokens/build/tokens.css";
import "#coldlight/base.css";
import { mount } from "svelte";
import { applyTier } from "#coldlight/effects/tier.ts";
import DeployPage from "./DeployPage.svelte";

applyTier(document.documentElement);
const root = document.getElementById("view");
if (root) mount(DeployPage, { target: root });
