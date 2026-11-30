// /connect is prerendered: its words and layout are static, and the hub puts its discovery
// head (canonical, cards) in place of app.html's marker when it serves it. The clients load
// in the browser through the generated API client.
export const prerender = true;
