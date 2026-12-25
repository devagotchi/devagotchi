// /cloud/customers/customer is prerendered: its words and layout are static, and the customer loads
// in the browser through the generated API client (`?tenant=` names them). It is private: the hub
// serves it with noindex and no discovery head (`apps/hub/src/ui/web/ui_build/http.rs`).
export const prerender = true;
