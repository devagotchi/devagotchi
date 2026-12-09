// The config says what its mode is, and builds the seam from it.
fn hosting(config: &HubConfig) -> Hosting {
    Hosting::new(config.multi_tenant(), config.analytics.enabled)
}
