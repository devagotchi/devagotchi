//! Amazon Route 53's REST API (2013-04-01) as its reference documents it (read 2026-12-21,
//! https://docs.aws.amazon.com/Route53/latest/APIReference/API_ListHostedZonesByName.html,
//! `API_ListResourceRecordSets.html`, `API_ChangeResourceRecordSets.html`,
//! https://docs.aws.amazon.com/Route53/latest/DeveloperGuide/api-requests-rest-responses.html,
//! `.../throttling-api-requests.html`): every call signed with Signature Version 4 (the access
//! key read from its credential scope, which must be `us-east-1/route53`, and a signed
//! `content-type` whenever one is sent); hosted zones from a name on; record sets from a name
//! on, in order (the caller picks its own name out); one change batch made all or none:
//! `CREATE` refused when the set exists, `DELETE` refused unless it names the set's TTL and
//! values exactly, `UPSERT`; refusals `<ErrorResponse>` (403 `UnrecognizedClientException`,
//! 400 `InvalidChangeBatch`, throttling a 400 `Throttling` "Rate exceeded"). The words of an
//! `InvalidChangeBatch` are as AWS's users report them; AWS's pages do not show them.

use std::collections::HashMap;

use axum::{
    Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};

use super::{Conflict, Gate, Kit, Shared};

pub(crate) const KIT: Kit = Kit {
    id: "route53",
    credentials: &[
        ("access_key_id", "AKIAFORTHEDNSTESTS01"),
        (
            "secret_access_key",
            "wJalrXUtnFEMI/K7MDENG+for-the-dns-tests",
        ),
    ],
    key: "AKIAFORTHEDNSTESTS01",
    router,
    zone_id,
    proxies: false,
    refused: "UnrecognizedClientException",
    next: "IAM user",
    failing: "InvalidChangeBatch",
};

const XMLNS: &str = "https://route53.amazonaws.com/doc/2013-04-01/";

fn zone_id(_: &str) -> String {
    "Z1PA6795UKMFR9".into()
}

fn xml(status: StatusCode, body: String) -> Response {
    (
        status,
        [(header::CONTENT_TYPE, "text/xml")],
        format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>{body}"),
    )
        .into_response()
}

fn error(status: StatusCode, code: &str, message: &str) -> Response {
    xml(
        status,
        format!(
            "<ErrorResponse xmlns=\"{XMLNS}\"><Error><Type>Sender</Type><Code>{code}</Code><Message>{message}</Message></Error><RequestId>410c2a4b-e435-49c9-8382-3770d80d7d4c</RequestId></ErrorResponse>"
        ),
    )
}

fn batch(message: &str) -> Response {
    xml(
        StatusCode::BAD_REQUEST,
        format!(
            "<InvalidChangeBatch xmlns=\"{XMLNS}\"><Messages><Message>{message}</Message></Messages><RequestId>b25f48e8-84fd-11e6-80d9-574e0c4664cb</RequestId></InvalidChangeBatch>"
        ),
    )
}

/// The access key a request is signed with, when its signature is shaped as AWS's must be.
fn access_key(headers: &HeaderMap) -> Option<String> {
    let authorization = headers.get("authorization")?.to_str().ok()?;
    let rest = authorization.strip_prefix("AWS4-HMAC-SHA256 Credential=")?;
    let (credential, rest) = rest.split_once(", SignedHeaders=")?;
    let (signed, signature) = rest.split_once(", Signature=")?;
    let mut scope = credential.split('/');
    let key = scope.next()?;
    let (_, region, service) = (scope.next()?, scope.next()?, scope.next()?);
    let typed = headers.contains_key(header::CONTENT_TYPE);
    let fits = region == "us-east-1"
        && service == "route53"
        && headers.contains_key("x-amz-date")
        && signature.len() == 64
        && signed.split(';').any(|name| name == "host")
        && (!typed || signed.split(';').any(|name| name == "content-type"));
    fits.then(|| key.to_string())
}

fn gate(books: &Shared, headers: &HeaderMap, call: String, write: bool) -> Result<(), Response> {
    match books
        .lock()
        .unwrap()
        .seen(call, write, access_key(headers).as_deref())
    {
        Gate::Pass => Ok(()),
        Gate::Throttle => Err(error(
            StatusCode::BAD_REQUEST,
            "Throttling",
            "Rate exceeded",
        )),
        Gate::Refuse => Err(error(
            StatusCode::FORBIDDEN,
            "UnrecognizedClientException",
            "The security token included in the request is invalid.",
        )),
    }
}

fn router(books: Shared) -> Router {
    Router::new()
        .route("/2013-04-01/hostedzonesbyname", get(zones))
        .route(
            "/2013-04-01/hostedzone/{zone}/rrset",
            get(sets).post(change),
        )
        .with_state(books)
}

async fn zones(
    State(books): State<Shared>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let from = query.get("dnsname").cloned().unwrap_or_default();
    let call = format!("GET /2013-04-01/hostedzonesbyname?dnsname={from}");
    if let Err(refusal) = gate(&books, &headers, call, false) {
        return refusal;
    }
    // A start, not a filter: the one zone is listed whatever name the list starts from.
    let zones: String = books
        .lock()
        .unwrap()
        .zone
        .iter()
        .map(|zone| {
            format!(
                "<HostedZone><Id>/hostedzone/{}</Id><Name>{}.</Name><CallerReference>MyUniqueIdentifier1</CallerReference><Config><PrivateZone>false</PrivateZone></Config><ResourceRecordSetCount>42</ResourceRecordSetCount></HostedZone>",
                zone.id, zone.name
            )
        })
        .collect();
    xml(
        StatusCode::OK,
        format!(
            "<ListHostedZonesByNameResponse xmlns=\"{XMLNS}\"><HostedZones>{zones}</HostedZones><DNSName>{from}</DNSName><IsTruncated>false</IsTruncated><MaxItems>10</MaxItems></ListHostedZonesByNameResponse>"
        ),
    )
}

async fn sets(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(zone): Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let from = query.get("name").cloned().unwrap_or_default();
    let call = format!("GET /2013-04-01/hostedzone/{zone}/rrset?name={from}");
    if let Err(refusal) = gate(&books, &headers, call, false) {
        return refusal;
    }
    let books = books.lock().unwrap();
    if books.zone_by_id(&zone).is_none() {
        return error(
            StatusCode::NOT_FOUND,
            "NoSuchHostedZone",
            "No hosted zone found with ID.",
        );
    }
    // Every set, by name then type: the caller picks out its own name.
    let mut keys: Vec<(String, String)> = books
        .records
        .iter()
        .map(|record| (record.name.clone(), record.kind.clone()))
        .collect();
    keys.sort();
    keys.dedup();
    let body: String = keys
        .iter()
        .map(|(name, kind)| {
            let held: Vec<_> = books
                .at(name)
                .into_iter()
                .filter(|record| &record.kind == kind)
                .collect();
            let values: String = held
                .iter()
                .map(|record| format!("<ResourceRecord><Value>{}</Value></ResourceRecord>", record.content))
                .collect();
            // As Route 53 answers a wildcard: its `*` written `\052`.
            let name = name.replace('*', "\\052");
            format!(
                "<ResourceRecordSet><Name>{name}.</Name><Type>{kind}</Type><TTL>{}</TTL><ResourceRecords>{values}</ResourceRecords></ResourceRecordSet>",
                held[0].ttl
            )
        })
        .collect();
    xml(
        StatusCode::OK,
        format!(
            "<ListResourceRecordSetsResponse xmlns=\"{XMLNS}\"><ResourceRecordSets>{body}</ResourceRecordSets><IsTruncated>false</IsTruncated><MaxItems>100</MaxItems></ListResourceRecordSetsResponse>"
        ),
    )
}

async fn change(
    State(books): State<Shared>,
    headers: HeaderMap,
    Path(zone): Path<String>,
    body: String,
) -> Response {
    let call = format!("POST /2013-04-01/hostedzone/{zone}/rrset {body}");
    if let Err(refusal) = gate(&books, &headers, call, true) {
        return refusal;
    }
    let Ok(document) = roxmltree::Document::parse(&body) else {
        return error(
            StatusCode::BAD_REQUEST,
            "InvalidInput",
            "The input is not valid.",
        );
    };
    let text = |name: &str| {
        document
            .descendants()
            .find(|node| node.tag_name().name() == name)
            .and_then(|node| node.text())
            .unwrap_or_default()
            .to_string()
    };
    let (action, name, kind) = (text("Action"), text("Name"), text("Type"));
    let ttl: u64 = text("TTL").parse().unwrap_or(300);
    let values: Vec<String> = document
        .descendants()
        .filter(|node| node.tag_name().name() == "Value")
        .filter_map(|node| node.text().map(str::to_string))
        .collect();
    let mut books = books.lock().unwrap();
    let host = name.trim_end_matches('.').to_ascii_lowercase();
    let now: Vec<_> = books
        .at(&host)
        .into_iter()
        .filter(|record| record.kind == kind)
        .collect();
    let set = format!("[name='{host}.', type='{kind}']");
    let made = match action.as_str() {
        "CREATE" if !now.is_empty() => {
            return batch(&format!(
                "Tried to create resource record set {set} but it already exists"
            ));
        }
        "DELETE" => {
            let mut held: Vec<String> = now.iter().map(|record| record.content.clone()).collect();
            let mut asked = values.clone();
            held.sort();
            asked.sort();
            if now.is_empty() || held != asked || now.iter().any(|record| record.ttl != ttl) {
                return batch(&format!(
                    "Tried to delete resource record set {set} but the values provided do not match the current values"
                ));
            }
            books.set(&host, &kind, &[], ttl)
        }
        "CREATE" | "UPSERT" => books.set(&host, &kind, &values, ttl),
        _ => {
            return error(
                StatusCode::BAD_REQUEST,
                "InvalidInput",
                "The input is not valid.",
            );
        }
    };
    match made {
        Ok(()) => xml(
            StatusCode::OK,
            format!(
                "<ChangeResourceRecordSetsResponse xmlns=\"{XMLNS}\"><ChangeInfo><Id>/change/C2682N5HXP0BZ4</Id><Status>PENDING</Status><SubmittedAt>2026-12-21T00:00:00.000Z</SubmittedAt></ChangeInfo></ChangeResourceRecordSetsResponse>"
            ),
        ),
        Err(Conflict::Cname) => batch(&format!(
            "RRSet of type {kind} with DNS name {host}. is not permitted as it conflicts with other records with the same DNS name in zone"
        )),
        Err(Conflict::Failing | Conflict::NotFound) => batch(&format!(
            "Tried to change resource record set {set} but it was refused"
        )),
    }
}
