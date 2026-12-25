// The seam answers from the tenancy mode; asking it here is the domain's own business.
fn hosted(config: &HubConfig) -> bool {
    config.multi_tenant()
}
