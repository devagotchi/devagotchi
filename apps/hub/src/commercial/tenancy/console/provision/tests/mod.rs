//! Adding a customer directly (`console/provision/`, POA&M 325), the whole router as it serves, a
//! file per subject; on the test Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`).

mod customers;
mod mailed;

use reqwest::header;
use serde_json::{Value, json};

use crate::commercial::tenancy::tests::tenants::Hosted;

/// `method` `path` (with `body`, a post) from the hub's own page as `cookie`: status and body.
async fn call(hub: &Hosted, path: &str, body: Option<Value>, cookie: &str) -> (u16, Value) {
    let url = format!("{}{path}", hub.url);
    let request = match body {
        Some(body) => hub.http.post(url).json(&body),
        None => hub.http.get(url),
    };
    let response = request
        .header("sec-fetch-site", "same-origin")
        .header(header::ORIGIN, &hub.url)
        .header(header::COOKIE, cookie)
        .send()
        .await
        .unwrap();
    let status = response.status().as_u16();
    (status, response.json().await.unwrap_or(Value::Null))
}

/// Grace Hopper as Customers › Add a customer sends her: on Pro, with the team's note and the
/// operator's two offers, her welcome link live `days`.
fn grace(email: &str, days: u16) -> Value {
    json!({
        "email": email,
        "first_name": "Grace",
        "last_name": "Hopper",
        "plan": "pro",
        "grant": { "cohort": "early-adopters", "ends": "" },
        "note": "Grace, this one is for you.",
        "offers": [
            { "percent_off": 50, "duration": "repeating", "months": 3 },
            { "percent_off": 20, "duration": "forever" }
        ],
        "days": days,
    })
}

/// The welcome link's token, after `/join#`.
fn token_in(text: &str) -> String {
    let at = text.find("/join#").expect("the welcome link") + "/join#".len();
    text[at..]
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .collect()
}
