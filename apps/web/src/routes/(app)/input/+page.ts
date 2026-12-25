// /input is prerendered: its words and layout are static, and the request named in its link
// (`?request=<id>`) loads in the browser through the generated API client. It is private: the
// hub serves it with noindex and no discovery head (`apps/hub/src/ui/web/ui_build/http.rs`).
export const prerender = true;
