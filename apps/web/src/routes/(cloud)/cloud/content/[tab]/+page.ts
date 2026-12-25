// /cloud/content/<tab> is prerendered, one page per tab (Posts, Guides, Help, Videos): its words and
// layout are static, and the content loads in the browser through the generated API client. It is
// private (`apps/hub/src/ui/web/ui_build/http.rs`).
import { TABS } from "./state.ts";

export const prerender = true;

export const entries = () => TABS.map((tab) => ({ tab }));
