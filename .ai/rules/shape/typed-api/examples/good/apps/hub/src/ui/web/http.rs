//! The typed routes of the domains without pages.

pub(crate) fn routes() -> Router<AppState> {
    Router::new().merge(crate::widgets::http::routes())
}
