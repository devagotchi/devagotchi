// /oauth/authorize is prerendered: its words and layout are static, and what the app asks for
// loads in the browser through the generated API client. The hub serves it from its own route
// (`engine/hub/src/identity/web/oauth.rs` `authorize`), after checking the request, as a private
// page whose form may lead on to the app's own address.
export const prerender = true;
