// The config says what its mode is.
fn counts_visits(config: &HubConfig) -> bool {
    config.multi_tenant() && config.analytics.enabled
}
