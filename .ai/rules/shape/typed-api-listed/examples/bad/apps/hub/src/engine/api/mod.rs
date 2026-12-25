pub fn domains() -> Vec<(&'static str, &'static [Endpoint])> {
    vec![("widgets", crate::widgets::http::ENDPOINTS)]
}
