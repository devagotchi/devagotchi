//! The edge's certificate question (`GET /tls/ask?domain=`, extended from C15's): yes for a name
//! on the service's list whose DNS does not point elsewhere, as for a space's live domain, and for
//! the server's public address on the list; no for any name nobody listed and for an address no
//! authority certifies, on whatever name the edge asks the hub by. A space's address under the
//! suffix is `crate::commercial::tenancy::hosts::tests::addresses`'.

use axum::http::StatusCode;

use super::{checked, hub};
use crate::deployment::hosts::model::{CertificateProof, DnsProof};

async fn ask(hub: &crate::commercial::tenancy::tests::hosted::Hosted, name: &str) -> StatusCode {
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

    // The server's public address on the list does (POA&M 108: a browser on the IP sends no name,
    // so the edge asks for the IP); a private one on the list does not, so its handshake fails at
    // once rather than waiting on a certificate nobody can give.
    let store = hub.accounts.store();
    for address in ["203.0.113.7", "10.0.0.20"] {
        crate::deployment::hosts::store::put(
            store,
            address,
            crate::deployment::hosts::model::NameKind::Address,
            None,
            "test",
            1,
        )
        .await
        .unwrap();
    }
    hub.hub.names.reload(store).await.unwrap();
    assert_eq!(ask(&hub, "203.0.113.7").await, StatusCode::OK);
    assert_eq!(ask(&hub, "10.0.0.20").await, StatusCode::NOT_FOUND);
}
