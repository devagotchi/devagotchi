// /agenticff/ticket is prerendered: the app is static files, so the ticket it shows comes from the
// address (`?project=` and `?id=`), read in the browser, and its story loads through the generated
// API client. It is private: the hub serves it with noindex and no discovery head
// (`apps/hub/src/ui/web/ui_build/http.rs`).
export const prerender = true;
