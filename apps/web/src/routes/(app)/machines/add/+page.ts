// /machines/add is prerendered: its words and layout are static, and the machine's lines and
// its readiness load in the browser through the generated API client. The hub serves it on GET
// (its POST is the Machines page's form) as a private page (`apps/hub/src/ui/web/ui_build/`).
export const prerender = true;
