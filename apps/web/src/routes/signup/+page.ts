// /signup is prerendered: its words and layout are static, and the sign-up rule loads in the
// browser through the generated API client. It is private (noindex): the hub serves it with no
// discovery head (`apps/hub/src/ui/web/ui_build/http.rs`).
export const prerender = true;
