//! The phone app's pages on a hosted hub over HTTP (`tenancy/tests/tenants.rs`'s world): each page
//! renders signed in, sends the signed out to sign in, and shows only the account's own
//! machines and boards.

use serde_json::{Value, json};

use crate::commercial::tenancy::tests::tenants::{Hosted, Person, hosted_with, refused};

pub(crate) async fn hosted() -> Option<Hosted> {
    hosted_with(None, |_, _| json!({})).await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn real_postgres_mcp_and_app_share_one_board_and_surface_storage_failures() {
    let test = or_skip!(crate::engine::store::testing::postgres());
    let hub = or_skip!(hosted_with(Some(&test.url), |_, _| json!({})));
    let mut alice = hub.first_connect("Claude").await;
    let bob = hub.first_connect("Codex").await;
    things_of(&hub, &mut alice).await;
    for path in ["/app", "/app/boards", "/app/boards/alpha"] {
        let (status, html) = page(&hub, path, &alice).await;
        assert_eq!(status, 200, "{path}: {html}");
        assert!(html.contains("alpha"), "{path}: {html}");
        if path != "/app/boards" {
            assert!(html.contains("A-PRIVATE-TICKET"), "{path}: {html}");
        }
        let (status, html) = page(&hub, path, &bob).await;
        assert!([200, 404].contains(&status), "{path}: {status}");
        assert!(!html.contains("A-PRIVATE-TICKET"));
    }
    let listed = hub
        .call(&mut alice, "board_list", json!({"project":"alpha"}))
        .await;
    assert!(!refused(&listed), "{listed}");
    let id_payload = devagotchi_mcp::outputs::payload_of(&listed);
    let id = id_payload["tickets"]
        .as_array()
        .unwrap_or_else(|| panic!("board_list shape: {listed}"))
        .iter()
        .find(|ticket| ticket["title"] == "A-PRIVATE-TICKET")
        .unwrap()["id"]
        .as_str()
        .unwrap();
    let ticket_path = format!("/app/tickets/alpha/{id}");
    assert_eq!(page(&hub, &ticket_path, &alice).await.0, 200);
    assert!(!hub.dir.path().join("account-boards").exists());
    sqlx::query("REVOKE SELECT ON devagotchi.board_tickets FROM devagotchi_hub")
        .execute(hub.accounts.store().admin())
        .await
        .unwrap();
    for path in [
        "/app",
        "/app/boards",
        "/app/boards/alpha",
        ticket_path.as_str(),
    ] {
        assert_eq!(page(&hub, path, &alice).await.0, 503, "{path}");
    }
    let refused_list = hub
        .call(&mut alice, "board_list", json!({"project":"alpha"}))
        .await;
    assert!(refused(&refused_list), "{refused_list}");
    sqlx::query("GRANT SELECT ON devagotchi.board_tickets TO devagotchi_hub")
        .execute(hub.accounts.store().admin())
        .await
        .unwrap();
    assert_eq!(page(&hub, &ticket_path, &alice).await.0, 200);
    assert!(!hub.dir.path().join("account-boards").exists());
}

pub(crate) async fn page(hub: &Hosted, path: &str, person: &Person) -> (u16, String) {
    Hosted::text(hub.get(path, Some(&person.cookie)).await).await
}

/// A's things: a machine that joined, a board with its getting-started ticket and one more
/// assigned to A (2 open). The machine's name as the hub stores it.
pub(crate) async fn things_of(hub: &Hosted, person: &mut Person) -> String {
    let added = hub
        .call(person, "machine_add", json!({ "name": "desk" }))
        .await;
    assert!(!refused(&added), "{added}");
    // It joins with its code, as `tenancy/tests/tenants.rs` enrolls one.
    let added = &devagotchi_mcp::outputs::payload_of(&added);
    let stored = added["manual"]
        .as_str()
        .unwrap()
        .split("--device ")
        .nth(1)
        .unwrap();
    let stored = stored.split(' ').next().unwrap().to_string();
    hub.enroll(&stored, added["code"].as_str().unwrap(), "desk-key")
        .await
        .unwrap();
    let bound = hub
        .call(person, "board_bind", json!({ "project": "alpha" }))
        .await;
    assert!(!refused(&bound), "{bound}");
    let me: Value =
        devagotchi_mcp::outputs::payload_of(&hub.call(person, "whoami", json!({})).await);
    let made = hub
        .call(
            person,
            "board_create",
            json!({ "project": "alpha", "title": "A-PRIVATE-TICKET", "assignee": me["subject"] }),
        )
        .await;
    assert!(!refused(&made), "{made}");
    stored
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_app_shows_only_the_accounts_own_machines_and_boards_in_one_frame() {
    let hub = or_skip!(hosted());
    let mut alice = hub.first_connect("Claude").await;
    let bob = hub.first_connect("Claude").await;
    things_of(&hub, &mut alice).await;

    let (status, home) = page(&hub, "/app", &alice).await;
    assert_eq!(status, 200, "{home}");
    for seen in [
        "id=\"needs-you\"",
        "id=\"machines\"",
        "id=\"boards\"",
        "desk",
        "alpha",
        "2 open",
    ] {
        assert!(home.contains(seen), "home shows {seen}: {home}");
    }
    assert!(
        home.contains("A-PRIVATE-TICKET"),
        "Needs you lists the ticket assigned to A"
    );
    assert!(home.contains("<body class=\"app\">"), "the app's frame");
    assert!(home.contains("<nav class=\"tabs\"><a href=\"/app\" aria-current=\"page\">"));
    assert!(home.contains("<span class=\"tab-label\">Overview</span>"));
    // The tabs in the order a swipe moves through them, AgenticFF second.
    let order: Vec<usize> = [
        "/app\"",
        "/app/boards\"",
        "/approvals\"",
        "/app/machines\"",
        "/app/me\"",
    ]
    .iter()
    .map(|href| home.find(&format!("<a href=\"{href}")).expect(href))
    .collect();
    assert!(order.windows(2).all(|pair| pair[0] < pair[1]), "{order:?}");
    // The Go to button and its sheet, a section per place.
    assert!(home.contains("id=\"focus-open\"") && home.contains("aria-controls=\"focus\""));
    for section in [
        "focus-agenticff",
        "focus-overview",
        "focus-machines",
        "focus-you",
    ] {
        assert!(home.contains(&format!("id=\"{section}\"")), "{section}");
    }
    for tab in ["/app/machines", "/app/boards", "/approvals"] {
        assert!(
            home.contains(&format!("<a href=\"{tab}\">")),
            "the tab bar leads to {tab}"
        );
    }
    assert_eq!(
        home.matches("<script").count(),
        2,
        "two scripts, both the app's own files"
    );
    assert!(home.contains("<script src=\"/assets/reveal.js\"></script>"));
    assert!(home.contains("<script src=\"/assets/app.js\" defer></script>"));
    assert!(
        home.contains("id=\"install\" hidden"),
        "the install banner waits for app.js"
    );

    for (path, tab) in [("/app/machines", "Machines"), ("/app/boards", "AgenticFF")] {
        let (status, html) = page(&hub, path, &alice).await;
        assert_eq!(status, 200, "{path}: {html}");
        assert!(
            html.contains(&format!("href=\"{path}\" aria-current=\"page\""))
                && html.contains(&format!("<span class=\"tab-label\">{tab}</span>")),
            "{path}"
        );
    }
    let (_, machines) = page(&hub, "/app/machines", &alice).await;
    assert!(machines.contains("desk"));
    let (_, boards) = page(&hub, "/app/boards", &alice).await;
    assert!(boards.contains("alpha") && boards.contains("2 open"));

    // B sees none of A's: not on any page of the app.
    for path in ["/app", "/app/machines", "/app/boards"] {
        let (status, html) = page(&hub, path, &bob).await;
        assert_eq!(status, 200, "{path}");
        for theirs in ["desk", "alpha", "A-PRIVATE-TICKET"] {
            assert!(!html.contains(theirs), "B's {path} shows A's {theirs}");
        }
    }
    // What the Go to sheet lists: each person's own boards and machines, and nobody else's.
    let focus = |person: &Person| {
        hub.http
            .get(format!("{}/app/focus", hub.url))
            .header(axum::http::header::COOKIE, person.cookie.clone())
            .send()
    };
    let mine: serde_json::Value = focus(&alice).await.unwrap().json().await.unwrap();
    assert_eq!(mine["boards"], serde_json::json!(["alpha"]), "{mine}");
    assert_eq!(mine["machines"][0]["name"], "desk", "{mine}");
    assert_eq!(mine["owner"], false, "{mine}");
    let theirs: serde_json::Value = focus(&bob).await.unwrap().json().await.unwrap();
    assert!(!theirs.to_string().contains("alpha") && !theirs.to_string().contains("desk"));
    let anonymous = hub
        .http
        .get(format!("{}/app/focus", hub.url))
        .send()
        .await
        .unwrap();
    assert_eq!(anonymous.status(), 401);

    let (_, home) = page(&hub, "/app", &bob).await;
    assert!(home.contains("No machines yet.") && home.contains("No boards yet."));
    assert!(home.contains("Nothing needs you."));
}

#[tokio::test]
async fn signed_out_the_app_sends_you_to_sign_in_and_back() {
    let hub = or_skip!(hosted());
    for (path, back) in [
        ("/app", "%2Fapp"),
        ("/app/machines", "%2Fapp%2Fmachines"),
        ("/app/boards", "%2Fapp%2Fboards"),
    ] {
        let answer = hub.get(path, None).await;
        assert_eq!(answer.status(), 303, "{path}");
        assert_eq!(
            answer.headers()["location"],
            format!("/auth/login?return_to={back}").as_str(),
            "{path}"
        );
    }
}

#[tokio::test]
async fn the_app_installs_at_app_and_opens_offline() {
    let hub = or_skip!(hosted());
    let manifest: Value = hub
        .get("/manifest.webmanifest", None)
        .await
        .json()
        .await
        .unwrap();
    // The hub installs its own build's app (D3). A test build is not a release (`dev`, or `ci-*`
    // in CI), so it serves the dev app beside the release one; both forms are checked in
    // site/assets_tests.rs.
    let (start_url, id) = match crate::ops::diagnostics::channel() {
        "release" => ("/app".to_owned(), "/app"),
        channel => (
            format!("/app?channel={channel}"),
            crate::site::pwa::DEV_APP_ID,
        ),
    };
    assert_eq!(manifest["start_url"], start_url.as_str());
    assert_eq!(manifest["id"], id);
    assert_eq!(manifest["display"], "standalone");
    assert_eq!(manifest["orientation"], "portrait");
    let purposes: Vec<&str> = manifest["icons"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|icon| icon["purpose"].as_str())
        .collect();
    assert!(
        purposes.contains(&"any") && purposes.contains(&"maskable"),
        "{manifest}"
    );
    // Android installs from PNGs: 192 and 512, and a maskable one of its own, each served as
    // image/png at the size it is listed at.
    let mut pngs = Vec::new();
    for icon in manifest["icons"].as_array().unwrap() {
        if icon["type"] != "image/png" {
            continue;
        }
        let answer = hub.get(icon["src"].as_str().unwrap(), None).await;
        assert_eq!(answer.headers()["content-type"], "image/png", "{icon}");
        let bytes = answer.bytes().await.unwrap();
        let side = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
        let tall = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
        assert_eq!(icon["sizes"], format!("{side}x{tall}"), "{icon}");
        pngs.push((
            icon["purpose"].as_str().unwrap().to_string(),
            side,
            icon["src"].clone(),
        ));
    }
    let any: Vec<u32> = pngs.iter().filter(|p| p.0 == "any").map(|p| p.1).collect();
    assert!(any.contains(&192) && any.contains(&512), "{manifest}");
    let maskable: Vec<_> = pngs.iter().filter(|p| p.0 == "maskable").collect();
    assert_eq!(maskable.len(), 1, "{manifest}");
    assert!(!pngs.iter().any(|p| p.0 == "any" && p.2 == maskable[0].2));

    // The page the service worker keeps for offline needs no sign-in, and it keeps it.
    let (status, offline) = Hosted::text(hub.get("/app/offline", None).await).await;
    assert_eq!(status, 200);
    assert!(offline.contains("<h1>You&#39;re offline</h1>"), "{offline}");
    assert!(
        offline.contains("<nav class=\"tabs\">"),
        "the offline page is the app's frame"
    );
    // The worker that keeps it is the UI build's (`apps/web/src/service-worker/route.ts` names the
    // frame it keeps, and its test holds it), served here with no browser cache.
    let worker = hub.get("/sw.js", None).await;
    assert_eq!(worker.status(), 200);
    assert_eq!(worker.headers()["cache-control"], "no-cache");
    let (_, worker) = Hosted::text(worker).await;
    assert!(
        worker.contains(crate::ui::web::ui_build::tests::WORKER_MARK),
        "{worker}"
    );
    let script = hub.get("/assets/app.js", None).await;
    assert_eq!(script.status(), 200);
    assert!(
        script.headers()["content-type"]
            .to_str()
            .unwrap()
            .starts_with("text/javascript")
    );
}

/// The app installs from the sign-in page a phone lands on, on a hosted hub and on the
/// one-owner hub alike, and from the landing page: the manifest, and a CSP that loads it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_sign_in_page_carries_the_manifest_a_phone_installs_from() {
    let hosted = or_skip!(hosted());
    let owned = or_skip!(crate::identity::web::tests::passkeys::world());
    let answers = [
        ("hosted /auth/login", hosted.get("/auth/login", None).await),
        (
            "one-owner /auth/login",
            owned.get("/auth/login", None).await,
        ),
        ("landing", hosted.get("/", None).await),
    ];
    for (what, answer) in answers {
        let csp = answer.headers()["content-security-policy"]
            .to_str()
            .unwrap()
            .to_string();
        let html = answer.text().await.unwrap();
        assert!(
            html.contains("<link rel=\"manifest\" href=\"/manifest.webmanifest\">"),
            "{what}"
        );
        assert!(html.contains("<meta name=\"theme-color\""), "{what}");
        for allowed in ["manifest-src 'self'", "img-src 'self'"] {
            assert!(csp.contains(allowed), "{what}: {csp}");
        }
    }
}

/// An operation as the broker answers it, for the hub's routed-jobs ring.
fn view(id: &str, state: &str, exit_code: Option<i32>) -> devagotchi_contracts::OperationView {
    serde_json::from_value(json!({
        "operation_id": id, "executable": "sh", "args": [], "cwd": "/", "deadline_ms": 1000,
        "state": state, "created_at_ms": 1_700_000_000_000u64, "updated_at_ms": 1_700_000_000_000u64,
        "exit_code": exit_code, "detail": null, "ownership_scope": "x",
        "cancellation_requested": false, "output_complete": false
    }))
    .unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_machines_page_shows_its_state_and_jobs_and_updates_from_here_only() {
    use devagotchi_contracts::{ResponseBody, StartOutput};
    let hub = or_skip!(hosted());
    let mut alice = hub.first_connect("Claude").await;
    let bob = hub.first_connect("Claude").await;
    let device = things_of(&hub, &mut alice).await;

    let (status, html) = page(&hub, "/app/machines", &alice).await;
    assert_eq!(status, 200);
    assert!(
        html.contains("<a href=\"/app/machines/desk\">"),
        "the list leads to the page"
    );
    let (status, html) = page(&hub, "/app/machines/desk", &alice).await;
    assert_eq!(status, 200, "{html}");
    assert!(html.contains("<h1>desk</h1>"));
    for seen in [
        "Status",
        "Offline",
        "Build",
        "Last seen",
        "Not since the hub started",
        "Update now",
    ] {
        assert!(html.contains(seen), "the page shows {seen}: {html}");
    }
    assert!(html.contains("action=\"/app/machines/desk/update\""));
    assert!(html.contains("No jobs through the hub yet."));
    assert!(html.contains("href=\"/app/machines\" aria-current=\"page\""));

    // The ring: the last 20 operations routed to it, newest first, each moved by later answers.
    let links = &hub.hub.links;
    for n in 0..25 {
        let start = ResponseBody::Start(StartOutput {
            operation: view(&format!("op-{n}"), "running", None),
            replayed: false,
        });
        links.jobs_saw(
            &device,
            Some(
                format!("echo job-{n} {}", "x".repeat(100))
                    .chars()
                    .take(80)
                    .collect(),
            ),
            &start,
        );
    }
    links.jobs_saw(
        &device,
        None,
        &ResponseBody::Operation(view("op-24", "succeeded", Some(0))),
    );
    links.jobs_saw(
        &device,
        None,
        &ResponseBody::Operation(view("op-0", "failed", Some(1))),
    );
    let jobs = links.recent_jobs(&device);
    assert_eq!(jobs.len(), crate::machines::link::RECENT_JOBS);
    assert_eq!(jobs[0].operation_id, "op-24");
    assert_eq!(
        (jobs[0].state.as_str(), jobs[0].exit_code),
        ("succeeded", Some(0))
    );
    assert!(
        jobs.iter().all(|job| job.operation_id != "op-0"),
        "the oldest fell out"
    );
    assert!(jobs.iter().all(|job| job.command.chars().count() <= 80));
    let (_, html) = page(&hub, "/app/machines/desk", &alice).await;
    assert!(
        html.contains("echo job-24") && html.contains("succeeded"),
        "{html}"
    );
    assert!(!html.contains("echo job-4 "), "only the last 20");

    // Update now: another site's form changes nothing; from here, it is the machine_update
    // call (audited), and the page says what it came to.
    let cross = hub
        .http
        .post(format!("{}/app/machines/desk/update", hub.url))
        .header("cookie", &alice.cookie)
        .header("sec-fetch-site", "cross-site")
        .send()
        .await
        .unwrap();
    assert_eq!(cross.status(), 403);
    let pressed = hub
        .form("/app/machines/desk/update", Some(&alice.cookie), &[])
        .await;
    assert_eq!(pressed.status(), 303);
    let to = pressed.headers()["location"].to_str().unwrap().to_string();
    assert!(
        to.starts_with("/app/machines/desk?state=failed&detail="),
        "{to}"
    );
    let (_, html) = page(&hub, &to, &alice).await;
    assert!(
        html.contains("id=\"update-result\"") && html.contains("Update: failed"),
        "{html}"
    );
    let audit = hub.hub.audit.after(0, 10_000).await.unwrap();
    let asked = (audit.iter())
        .filter(|r| r.tool == "machine.update" && r.broker == device)
        .count();
    assert_eq!(asked, 1, "the update is in the audit");

    // Not B's: no page, no update, and the name says nothing about A.
    let (status, html) = page(&hub, "/app/machines/desk", &bob).await;
    assert_eq!(status, 404);
    assert!(!html.contains("echo job"));
    let theirs = hub
        .form("/app/machines/desk/update", Some(&bob.cookie), &[])
        .await;
    let to = theirs.headers()["location"].to_str().unwrap().to_string();
    assert!(
        to.contains("state=failed") && to.contains("no%20broker%20named"),
        "{to}"
    );
    let signed_out = hub.get("/app/machines/desk", None).await;
    assert_eq!(
        signed_out.headers()["location"],
        "/auth/login?return_to=%2Fapp%2Fmachines%2Fdesk"
    );
}
