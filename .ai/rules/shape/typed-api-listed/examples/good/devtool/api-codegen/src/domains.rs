pub fn registry(domain: &str) -> Result<Registry, String> {
    match domain {
        "widgets" => Ok(Registry::default()),
        other => Err(other.to_owned()),
    }
}
