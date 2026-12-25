// /notify is prerendered: its words and layout are static, and where this device is loads in the
// browser, from the hub through the generated API client and from the browser (src/api/push.ts).
// It is private: the hub serves it with noindex and no discovery head
// (`apps/hub/src/ui/web/ui_build/http.rs`).
export const prerender = true;
