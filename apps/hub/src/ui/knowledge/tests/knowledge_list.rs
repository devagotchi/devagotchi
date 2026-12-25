#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn it_answers_every_entry_to_anyone_and_may_be_cached() {
    let hub = or_skip!(crate::commercial::tenancy::tests::tenants::hosted_with(
        None,
        |_, _| { serde_json::json!({}) }
    ));
    let response = hub.get(super::super::http::KNOWLEDGE_LIST.path, None).await;
    assert_eq!(response.status(), 200, "knowledge is public content");
    assert_eq!(response.headers()["cache-control"], "public, max-age=300");
    let answer: serde_json::Value = response.json().await.unwrap();
    let entries = answer["entries"].as_array().unwrap();
    let lease = entries
        .iter()
        .find(|e| e["id"] == "agenticff.lease.one-owner")
        .unwrap();
    assert_eq!(lease["domain"], "agenticff");
    assert_eq!(lease["topic"], "lease");
    assert_eq!(lease["kind"], "drop");
    assert_eq!(lease["level"], "start");
}
