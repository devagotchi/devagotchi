use super::*;

#[test]
fn each_method_is_its_http_name() {
    let all = [
        (HttpMethod::Get, "GET"),
        (HttpMethod::Post, "POST"),
        (HttpMethod::Put, "PUT"),
        (HttpMethod::Patch, "PATCH"),
        (HttpMethod::Delete, "DELETE"),
    ];
    for (method, name) in all {
        assert_eq!(method.as_str(), name);
    }
}
