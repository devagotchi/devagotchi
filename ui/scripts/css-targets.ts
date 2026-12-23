// The browsers the CSS is built for: those that draw light-dark() themselves (Baseline widely
// available, ui.md U20). Left to its default the minifier rewrites every light-dark() into a pair of
// --lightningcss-light/dark variables, which a colour token resolves where it is declared (the page's
// root), so no scope inside could ever take the other mode: not data-mode on a section, not the
// inverse surface (ADR 0014). Native, each resolves where it is used. The app's build
// (vite.config.ts) and Storybook's (.storybook/main.ts) both read this.
export const CSS_TARGETS = ["chrome123", "edge123", "firefox120", "safari17.5"];
