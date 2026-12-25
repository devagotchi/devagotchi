//! A part's requests go to its own name only once the hub has proven that name (its certificate
//! one a browser trusts, its DNS here): a name given Cloud Admin whose certificate check fails
//! does not receive them (the operator's way in when `ops.` had no certificate, 2026-12-21), and
//! one that loses its proof stops receiving them at the next check.

use axum::http::StatusCode;

use super::{at, checked, get, hub, location, proven};
use crate::deployment::hosts::model::{CertificateProof, DnsProof};

#[tokio::test]
async fn cloud_admin_is_sent_to_its_own_name_only_once_that_name_is_proven() {
    let Some((hub, port)) = hub().await else {
        return;
    };
    let host = |name: &str| format!("{name}:{port}");
    let ops = at("ops.example.localhost", &port);
    // Its check fails: no certificate. The panel answers where it is asked.
    checked(
        &hub,
        &["ops.example.localhost"],
        DnsProof::Here,
        CertificateProof::Failed,
    )
    .await;
    for on in ["app.example.localhost", "example.localhost"] {
        let cloud = get(&hub, &host(on), "/cloud").await;
        assert_eq!(cloud.status(), StatusCode::OK, "{on}");
    }
    // A certificate no browser trusts is no proof either, nor one for a name pointed elsewhere.
    for (dns, certificate) in [
        (DnsProof::Here, CertificateProof::Untrusted),
        (DnsProof::Elsewhere, CertificateProof::Valid),
    ] {
        checked(&hub, &["ops.example.localhost"], dns, certificate).await;
        let cloud = get(&hub, &host("app.example.localhost"), "/cloud").await;
        assert_eq!(cloud.status(), StatusCode::OK, "{dns:?} {certificate:?}");
    }
    // Proven: the panel's paths are sent there, with the query; the app's stay.
    proven(&hub, &["ops.example.localhost"]).await;
    let cloud = get(
        &hub,
        &host("app.example.localhost"),
        "/cloud/customers?tab=staff",
    )
    .await;
    assert_eq!(cloud.status(), StatusCode::PERMANENT_REDIRECT);
    assert_eq!(location(&cloud), format!("{ops}/cloud/customers?tab=staff"));
    let entry = get(&hub, &host("app.example.localhost"), "/ops").await;
    assert_eq!(
        (entry.status(), location(&entry)),
        (StatusCode::SEE_OTHER, "/cloud".into())
    );
    assert_eq!(
        get(&hub, &host("ops.example.localhost"), "/cloud")
            .await
            .status(),
        StatusCode::OK
    );
    // The API and sign-in answer on every name, the panel's included.
    for path in ["/api/v1/tenancy/console", "/auth/login"] {
        let answer = get(&hub, &host("app.example.localhost"), path).await;
        assert_ne!(answer.status(), StatusCode::PERMANENT_REDIRECT, "{path}");
    }
    // It loses its proof: the next check stops sending the panel there.
    checked(
        &hub,
        &["ops.example.localhost"],
        DnsProof::Here,
        CertificateProof::Failed,
    )
    .await;
    assert_eq!(
        get(&hub, &host("app.example.localhost"), "/cloud")
            .await
            .status(),
        StatusCode::OK
    );
}

/// Every part's own name, proven: each path goes to its part's name, the site's root to the
/// site's, and sign-in on a name of the site goes to the app's, where its session is used.
#[tokio::test]
async fn each_part_s_proven_name_receives_its_paths() {
    let Some((hub, port)) = hub().await else {
        return;
    };
    let host = |name: &str| format!("{name}:{port}");
    proven(
        &hub,
        &[
            "example.localhost",
            "www.example.localhost",
            "app.example.localhost",
            "auth.example.localhost",
            "mcp.example.localhost",
            "api.example.localhost",
            "ops.example.localhost",
        ],
    )
    .await;
    let site = at("example.localhost", &port);
    let app = at("app.example.localhost", &port);
    let auth = at("auth.example.localhost", &port);
    for (on, path, to) in [
        ("app.example.localhost", "/docs", format!("{site}/docs")),
        (
            "app.example.localhost",
            "/blog/welcome",
            format!("{site}/blog/welcome"),
        ),
        (
            "ops.example.localhost",
            "/feed.xml",
            format!("{site}/feed.xml"),
        ),
        ("auth.example.localhost", "/home", format!("{app}/home")),
        (
            "example.localhost",
            "/oauth/authorize?client_id=c",
            format!("{auth}/oauth/authorize?client_id=c"),
        ),
        ("www.example.localhost", "/", format!("{site}/")),
        ("mcp.example.localhost", "/", format!("{site}/")),
        (
            "example.localhost",
            "/auth/login?return_to=/home",
            format!("{app}/auth/login?return_to=/home"),
        ),
        ("203.0.113.7", "/", format!("{site}/")),
    ] {
        let answer = get(&hub, &host(on), path).await;
        assert_eq!(
            answer.status(),
            StatusCode::PERMANENT_REDIRECT,
            "{on}{path}"
        );
        assert_eq!(location(&answer), to, "{on}{path}");
    }
    // Answered where asked: sign-in on the app's name and on sign-in's, the API, the AI address
    // and every `.well-known` document on every name, each name's own root, and what every name
    // answers.
    for (on, path) in [
        ("app.example.localhost", "/auth/login"),
        ("auth.example.localhost", "/auth/login"),
        ("app.example.localhost", "/api/v1/identity/session"),
        ("example.localhost", "/api/v1/identity/session"),
        ("app.example.localhost", "/mcp"),
        (
            "example.localhost",
            "/.well-known/oauth-authorization-server",
        ),
        (
            "app.example.localhost",
            "/.well-known/oauth-protected-resource/mcp",
        ),
        ("example.localhost", "/"),
        ("mcp.example.localhost", "/healthz"),
        ("example.localhost", "/blog/welcome"),
        ("app.example.localhost", "/assets/content.js"),
        ("example.localhost", "/.well-known/devagotchi.json"),
    ] {
        let answer = get(&hub, &host(on), path).await;
        assert_ne!(
            answer.status(),
            StatusCode::PERMANENT_REDIRECT,
            "{on}{path}"
        );
        assert!(!answer.status().is_server_error(), "{on}{path}");
    }
}
