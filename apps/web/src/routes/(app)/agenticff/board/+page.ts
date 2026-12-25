// /agenticff/board is prerendered: the app is static files, so the board it shows comes from the
// address (`?project=`), read in the browser, and its tickets load through the generated API client.
// It is private: the hub serves it with noindex and no discovery head
// (`apps/hub/src/ui/web/ui_build/http.rs`).
export const prerender = true;
