// /account/address is prerendered: its words and layout are static, and the space's addresses load
// in the browser through the generated API client. It is private: the hub serves every page under
// /account/ with noindex and no discovery head (`apps/hub/src/ui/web/ui_build/http.rs`).
export const prerender = true;
