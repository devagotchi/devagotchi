//! The edge's certificate question (`GET /tls/ask?domain=`, extended from C15's): yes for a name
//! on the service's list whose DNS does not point elsewhere, as for a space's live domain; no for
//! any name nobody listed, on whatever name the edge asks the hub by.

use axum::http::StatusCode;

use super::{checked, hub};
use crate::hosts::model::{CertificateProof, DnsProof};

async fn ask(hub: &crate::tenancy::tests::hosted::Hosted, name: &str) -> StatusCode {
    hub.http
        .get(format!("{}/tls/ask?domain={name}", hub.url))
        .header(axum::http::header::HOST, "hub:8787")
        .send()
        .await
        .unwrap()
        .status()
}

#[tokio::test]
async fn the_edge_gets_a_yes_for_listed_names_only() {
    let Some((hub, _)) = hub().await else {
        return;
    };
    // The install's names, before any check (a handshake reaching here is the first visit).
    for name in [
        "ops.example.localhost",
        "Example.Localhost.",
        "www.example.localhost",
    ] {
        assert_eq!(ask(&hub, name).await, StatusCode::OK, "{name}");
    }
    for name in [
        "stranger.example.sh",
        "203.0.113.7",
        "not a name",
        "localhost",
    ] {
        assert_eq!(ask(&hub, name).await, StatusCode::NOT_FOUND, "{name}");
    }
    // A listed name whose DNS points elsewhere gets none.
    checked(
        &hub,
        &["ops.example.localhost"],
        DnsProof::Elsewhere,
        CertificateProof::Failed,
    )
    .await;
    assert_eq!(
        ask(&hub, "ops.example.localhost").await,
        StatusCode::NOT_FOUND
    );
    // A space's live domain still does (C15).
    hub.hub.domains.mark("spare-domain.example", true);
    assert_eq!(ask(&hub, "spare-domain.example").await, StatusCode::OK);
}
