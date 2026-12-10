//! Widgets' routes, written by hand.

pub(crate) fn routes() -> Router<AppState> {
    Router::new().route("/api/v1/widgets", get(list))
}
