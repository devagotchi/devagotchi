// A page outside `tenancy/` asking whether the hub is hosted, instead of the seam's question.
fn sign_up_offered(config: &HubConfig) -> bool {
    config.multi_tenant()
}
