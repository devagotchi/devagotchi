// /ops/tokens is prerendered: its words and layout are static, and the numbers load in the
// browser through the generated API client. It is private: the hub serves every page under
// /ops/ with noindex and no discovery head (`apps/hub/src/ui/web/ui_build/http.rs`).
export const prerender = true;
