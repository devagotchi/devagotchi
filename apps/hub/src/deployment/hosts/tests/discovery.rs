//! Every name's documents name that name (ADR 0011): the hub's discovery document, the OAuth
//! authorization server's metadata and the protected resource's, on the address, on a name of no
//! part and on a part's own name; once a part's name is proven, that name.

use serde_json::{Value, json};

use super::{IP, at, get, hub, proven};

async fn json_at(
    hub: &crate::commercial::tenancy::tests::hosted::Hosted,
    host: &str,
    path: &str,
) -> Value {
    get(hub, host, path).await.json().await.unwrap()
}

#[tokio::test]
async fn discovery_on_each_name_names_that_name() {
    let Some((hub, port)) = hub().await else {
        return;
    };
    for name in [IP, "www.example.localhost", "mcp.example.localhost"] {
        let host = format!("{name}:{port}");
        let here = at(name, &port);
        let card = json_at(&hub, &host, "/.well-known/devagotchi.json").await;
        assert_eq!(card["url"], here.as_str(), "{name}: {card}");
        assert_eq!(card["site"], here.as_str(), "{name}: {card}");
        assert_eq!(card["mcp"], format!("{here}/mcp"), "{name}: {card}");
        assert_eq!(card["api"], format!("{here}/api"), "{name}: {card}");
        assert_eq!(
            card["sign_in"],
            format!("{here}/auth/login"),
            "{name}: {card}"
        );

        let issuer = json_at(&hub, &host, "/.well-known/oauth-authorization-server").await;
        assert_eq!(issuer["issuer"], here.as_str(), "{name}: {issuer}");
        assert!(
            issuer["authorization_endpoint"]
                .as_str()
                .unwrap()
                .starts_with(&format!("{here}/oauth/")),
            "{name}: {issuer}"
        );

        let resource = json_at(&hub, &host, "/.well-known/oauth-protected-resource/mcp").await;
        assert_eq!(
            resource["resource"],
            format!("{here}/mcp"),
            "{name}: {resource}"
        );
        assert_eq!(
            resource["authorization_servers"],
            json!([here]),
            "{name}: {resource}"
        );
    }
}

#[tokio::test]
async fn once_a_part_s_name_is_proven_every_name_s_documents_name_it() {
    let Some((hub, port)) = hub().await else {
        return;
    };
    proven(&hub, &["auth.example.localhost", "mcp.example.localhost"]).await;
    let (auth, mcp) = (
        at("auth.example.localhost", &port),
        at("mcp.example.localhost", &port),
    );
    let here = at(IP, &port);
    let card = json_at(
        &hub,
        &format!("{IP}:{port}"),
        "/.well-known/devagotchi.json",
    )
    .await;
    assert_eq!(card["url"], here.as_str(), "{card}");
    assert_eq!(card["mcp"], format!("{mcp}/mcp"), "{card}");
    assert_eq!(card["sign_in"], format!("{auth}/auth/login"), "{card}");
    let resource = json_at(
        &hub,
        &format!("mcp.example.localhost:{port}"),
        "/.well-known/oauth-protected-resource/mcp",
    )
    .await;
    assert_eq!(resource["resource"], format!("{mcp}/mcp"), "{resource}");
    assert_eq!(
        resource["authorization_servers"],
        json!([auth]),
        "{resource}"
    );
    let issuer = json_at(
        &hub,
        &format!("auth.example.localhost:{port}"),
        "/.well-known/oauth-authorization-server",
    )
    .await;
    assert_eq!(issuer["issuer"], auth.as_str(), "{issuer}");
}
