//! The site's header, in the top bar of every page for someone signed out (POA&M 317): the site's
//! own links (`landing.json` `header`: About, Talk to an expert), Sign in, and beside it the
//! sign-up button when this hub takes sign-ups now, in the words of who may sign up
//! (`plans::sign_up_label`: Start for free, Join the waiting list, Have an invite?). The bar is
//! the web shell's (`web::pages`); what it offers a stranger is the site's, drawn here.

use super::plans::{SIGN_UP, sign_up_label};
use crate::AppState;
use crate::commercial::tenancy::access::Admission;
use crate::site::{Ctx, Site, text::attr};

/// The sign-up button's label when this hub takes sign-ups now: a hosted hub's with its own
/// accounts, unless nobody may sign up.
pub fn sign_up(state: &AppState) -> Option<String> {
    let config = &state.hub.config;
    if state.passkeys.is_none() {
        return None;
    }
    let admission = Admission::of(config);
    if admission == Admission::Nobody {
        return None;
    }
    let site = config.site();
    let label = Ctx::new(&site).plain(sign_up_label(&site, admission));
    Some(label)
}

/// The header for a browser signed out on `return_to` (where Sign in comes back to), with the
/// sign-up button labelled `sign_up` when there is one.
pub fn nav(site: &Site, ctx: &Ctx, sign_up: Option<&str>, return_to: &str) -> String {
    let header = &site.landing.header;
    let links: String = header
        .links
        .iter()
        .map(|link| {
            let href = ctx.plain(&link.href);
            if !crate::site::safe_href(&href) {
                ctx.problem(format!(
                    "header link {href:?} is not a path, #anchor, https: or mailto:"
                ));
            }
            format!(
                "<a class=\"bar-link\" href=\"{}\">{}</a>",
                attr(&href),
                ctx.inline(&link.label)
            )
        })
        .collect();
    let sign_in = site
        .landing
        .sign_in
        .pick("default")
        .map(|label| ctx.plain(label))
        .unwrap_or_default();
    let primary = if sign_up.is_some() { "" } else { " primary" };
    let up = sign_up
        .map(|label| {
            format!(
                "<a class=\"button primary\" href=\"{SIGN_UP}\">{}</a>",
                attr(label)
            )
        })
        .unwrap_or_default();
    format!(
        "<nav class=\"site-nav\" aria-label=\"{}\"><span class=\"bar-links\">{links}</span>\
<a class=\"button{primary}\" href=\"/auth/login?return_to={}\">{}</a>{up}</nav>",
        attr(&ctx.plain(&header.label)),
        attr(&crate::ui::web::encode(return_to)),
        attr(&sign_in),
    )
}
