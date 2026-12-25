//! The scripts a public page runs, on a hosted hub with the whole router as it serves: the
//! landing page's JSON-LD (data, never run) and its walkthrough's script, on it alone; a page
//! from the UI's build (`web/ui_build`), its start-up script, which that page's policy names by
//! its hash; and nothing else, anywhere.

use axum::http::header;

use super::discovery::{PUBLIC, hosted};

#[tokio::test]
async fn every_public_page_runs_only_the_scripts_its_policy_names() {
    let hub = or_skip!(hosted());
    for path in PUBLIC {
        let response = hub
            .http
            .get(format!("{}{path}", hub.url))
            .send()
            .await
            .unwrap();
        let policy = response
            .headers()
            .get(header::CONTENT_SECURITY_POLICY)
            .map(|value| value.to_str().unwrap().to_string())
            .unwrap_or_default();
        let html = response.text().await.unwrap();
        let scripts = html.matches("<script").count();
        let data = html
            .matches("<script type=\"application/ld+json\">")
            .count();
        let ours = html
            .matches("<script src=\"/assets/landing.js\" defer></script>")
            .count();
        let started = crate::ui::web::ui_build::inline_script_hashes(&html);
        for hash in &started {
            assert!(
                policy.contains(hash),
                "{path}: its policy names {hash}: {policy}"
            );
        }
        assert_eq!(scripts, data + ours + started.len(), "{path}");
        assert_eq!(data > 0, path == "/", "{path}");
        assert_eq!(ours, usize::from(path == "/"), "{path}");
    }
}
