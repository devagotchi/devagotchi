// The same page asks the seam its question by name.
fn sign_up_offered(config: &HubConfig) -> bool {
    config.hosting().takes_strangers()
}
