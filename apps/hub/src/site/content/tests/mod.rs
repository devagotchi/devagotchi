//! The content domain's tests, a file per subject: the model's check and the site's files
//! (`schema`, no store), the pages each kind is served as with its structured data (`pages`), the
//! feed and the sitemap (`feed`), each change and its audit line (`changes`) and who may see and
//! change it (`permissions`). Over HTTP as the router serves them, on a hosted hub run by
//! `github:42` whose site directory holds the items below, on the test Postgres
//! (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets it).

mod changes;
mod feed;
mod pages;
mod permissions;
mod schema;

use reqwest::header;
use serde_json::{Value, json};

use crate::commercial::tenancy::tests::tenants::{Hosted, hosted_with};

/// A hosted hub run by `github:42`, its site the built-in one with these items of its own.
pub(super) struct World {
    pub(super) hub: Hosted,
}

/// A post, published.
pub(super) const POST: &str = r#"+++
title = "Hello from {product}"
description = "The first post."
author = "Ada"
tags = ["news", "launch"]
status = "published"
published = 2026-12-01
share_image = "preview.png"
+++
## Why

A **first** post, with [a link](https://example.org).

```sh
echo "<b>not bold</b>"
```
"#;

/// A draft: never served.
pub(super) const DRAFT: &str = r#"+++
title = "Not yet"
description = "A draft."
author = "Ada"
status = "draft"
+++
Secret words of a draft.
"#;

/// Scheduled for the far future: not served yet.
pub(super) const LATER: &str = r#"+++
title = "Coming later"
description = "Scheduled."
author = "Ada"
status = "scheduled"
published = 2099-01-01T09:00:00Z
+++
Not yet.
"#;

/// Scheduled for a time already past: served.
pub(super) const DUE: &str = r#"+++
title = "Went out on time"
description = "Scheduled and due."
author = "Ada"
tags = ["news"]
status = "scheduled"
published = 2026-11-01T09:00:00Z
+++
It is out.
"#;

/// A how-to with its YouTube video, a step's picture and a step's part of the video.
pub(super) const HOW_TO: &str = r#"+++
kind = "how_to"
title = "Connect an AI"
description = "Three steps."
author = "Ada"
status = "published"
published = 2026-12-02
category = "Getting started"
minutes = 3
[video]
youtube = "dQw4w9WgXcQ"
seconds = 90
[[steps]]
title = "Open the settings"
text = "Open **Settings**."
image = "preview.png"
start = 0
end = 20
[[steps]]
title = "Add it"
text = "Add the address."
[[steps]]
title = "Approve"
text = "Approve it."
start = 40
end = 60
+++
What a how-to says before its steps.
"#;

/// A video on YouTube.
pub(super) const VIDEO: &str = r#"+++
title = "The tour"
description = "Two minutes around it."
author = "Ada"
status = "published"
published = 2026-12-03
[video]
youtube = "aqz-KE-bpKQ"
seconds = 120
+++
"#;

/// A changelog entry.
pub(super) const RELEASE: &str = r#"+++
title = "Version 1.2.0"
description = "What changed."
author = "Ada"
status = "published"
published = 2026-12-04
release = "1.2.0"
+++
- Faster.
"#;

/// A help article.
pub(super) const HELP: &str = r#"+++
title = "How do I sign in?"
description = "With a passkey."
author = "Ada"
status = "published"
published = 2026-12-05
category = "Accounts"
+++
## Passkeys

Use one.

## Passwords

Or a password.

## Both

Either works.
"#;

/// Every item of the world's site, by its path in the site directory.
pub(super) const ITEMS: [(&str, &str); 8] = [
    ("content/blog/hello.md", POST),
    ("content/blog/not-yet.md", DRAFT),
    ("content/blog/later.md", LATER),
    ("content/blog/due.md", DUE),
    ("content/guides/connect-an-ai.md", HOW_TO),
    ("content/videos/tour.md", VIDEO),
    ("content/changelog/v1-2-0.md", RELEASE),
    ("content/help/sign-in.md", HELP),
];

/// A site directory: the built-in `site.json` and `items`.
pub(super) fn site_dir(root: &std::path::Path, items: &[(&str, &str)]) -> std::path::PathBuf {
    let site = root.join("site");
    std::fs::create_dir_all(site.join("content")).unwrap();
    std::fs::write(
        site.join("site.json"),
        include_str!("../../../../../site/default/site.json"),
    )
    .unwrap();
    for (path, text) in items {
        let file = site.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
    site
}

pub(super) async fn world() -> Option<World> {
    let hub = hosted_with(None, |dir, _| {
        let site = site_dir(dir, &ITEMS);
        json!({ "operators": ["github:42"], "site": { "dir": site.to_string_lossy() } })
    })
    .await?;
    Some(World { hub })
}

/// The operator signed in, as their browser's cookie, and their account.
pub(super) async fn operator(world: &World) -> (String, String) {
    let cookie =
        crate::commercial::tenancy::web::tests::operator::operator_cookie(&world.hub).await;
    let id = world.hub.config.owner_id().unwrap().to_string();
    (id, cookie)
}

/// `email`'s account holding the built-in role `role`, signed in: its id and its cookie.
pub(super) async fn holding(world: &World, email: &str, role: &str) -> (String, String) {
    let accounts = &world.hub.accounts;
    let account = accounts
        .sign_up_password(email, "a long enough password")
        .await
        .unwrap();
    accounts
        .authz()
        .grant(&account.id, role, "server", None)
        .await
        .unwrap();
    // The session a sign-in opens, and for staff the panel's own beside it (ADR 0011).
    let cookie = format!(
        "dg_session={}; dg_staff={}",
        accounts.open_session(&account.id, None).await.unwrap(),
        accounts.open_staff_session(&account.id).await.unwrap()
    );
    (account.id, cookie)
}

/// A public page: its status, its Content-Security-Policy and its body.
pub(super) async fn page(world: &World, path: &str) -> (u16, String, String) {
    let response = world
        .hub
        .http
        .get(format!("{}{path}", world.hub.url))
        .send()
        .await
        .unwrap();
    let status = response.status().as_u16();
    let csp = response
        .headers()
        .get(header::CONTENT_SECURITY_POLICY)
        .map(|value| value.to_str().unwrap().to_string())
        .unwrap_or_default();
    (status, csp, response.text().await.unwrap())
}

/// What Cloud Admin › Content reads, as this hub's own page asks (`cookie` None: signed out).
pub(super) async fn list(world: &World, cookie: Option<&str>) -> (u16, Value) {
    let mut request = world
        .hub
        .http
        .get(format!("{}/api/v1/content", world.hub.url))
        .header("sec-fetch-site", "same-origin");
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    let response = request.send().await.unwrap();
    let status = response.status().as_u16();
    (status, response.json().await.unwrap_or(Value::Null))
}

/// A change posted to `/api/v1/content/<path>` from `origin`.
pub(super) async fn post_from(
    world: &World,
    path: &str,
    cookie: &str,
    origin: &str,
    body: Value,
) -> (u16, Value) {
    let response = world
        .hub
        .http
        .post(format!("{}/api/v1/content/{path}", world.hub.url))
        .header(header::ORIGIN, origin)
        .header(header::COOKIE, cookie)
        .json(&body)
        .send()
        .await
        .unwrap();
    let status = response.status().as_u16();
    (status, response.json().await.unwrap_or(Value::Null))
}

/// A change from this hub's own page.
pub(super) async fn post(world: &World, path: &str, cookie: &str, body: Value) -> (u16, Value) {
    post_from(world, path, cookie, &world.hub.url.clone(), body).await
}

/// Refused with `code` and `status`, leading back to Cloud Admin › Content.
pub(super) fn refused(answer: &(u16, Value), status: u16, code: &str) {
    let (got, body) = answer;
    assert_eq!(*got, status, "{body}");
    assert_eq!(body["error"]["code"], code, "{body}");
    assert!(
        !body["error"]["message"].as_str().unwrap().is_empty(),
        "{body}"
    );
    assert_eq!(body["error"]["next"], "/cloud/content/posts", "{body}");
}

/// The structured data a page carries, each block parsed.
pub(super) fn json_ld(html: &str) -> Vec<Value> {
    html.split("<script type=\"application/ld+json\">")
        .skip(1)
        .map(|rest| serde_json::from_str(rest.split("</script>").next().unwrap()).unwrap())
        .collect()
}

/// The latest events of the hub's home tenant: where content changes are audited.
pub(super) async fn chain(world: &World) -> Vec<(String, String, String)> {
    let accounts = &world.hub.accounts;
    let home = accounts.home_tenant().await.unwrap();
    accounts
        .events(&home, 50)
        .await
        .unwrap()
        .into_iter()
        .map(|event| (event.actor, event.event, event.detail))
        .collect()
}

/// A new post as the form sends it.
pub(super) fn new_post(slug: &str) -> Value {
    json!({
        "kind": "post", "slug": slug, "title": "Written here", "description": "From Cloud Admin.",
        "author": "Grace", "tags": ["notes"], "body": "Written in the hub.",
        "share_image": null, "category": null, "order": null, "release": null, "steps": [],
        "minutes": null, "video": null
    })
}
