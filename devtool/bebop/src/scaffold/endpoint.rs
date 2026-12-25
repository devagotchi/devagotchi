//! A new endpoint of a hub domain, each part written where the typed API's pattern puts it
//! (`.ai/engine/patterns/api.md`, "Adding an endpoint, in order"), the authoring framework's F3b:
//! its wire types in `model.rs`, its operation in `service.rs`, its `Endpoint` constant, its
//! handler and its route in `http.rs`; the domain's line in `api::domains()` and
//! `api::models`, and its types in api-codegen's registry; the domain's routes mounted once.
//! Its `ai` is `Ai::Later` with the plan row the person names, so the API's tests hold it.

use std::path::Path;

use super::{DOMAINS, Writes, read, valid_name};
use crate::checks::Broken;

/// The hub's list of domains with a typed API, and their models.
const API: &str = "apps/hub/src/engine/api/mod.rs";
/// api-codegen's registry of each domain's wire types.
const CODEGEN: &str = "devtool/api-codegen/src/domains.rs";
/// Where the typed routes of each domain without pages are merged into the hub's router.
const MOUNT: &str = "apps/hub/src/ui/web/http.rs";
/// A domain's routes are merged last in this function.
const MOUNT_ANCHOR: &str = "pub(crate) fn routes() -> Router<AppState> {";

/// What `bebop new endpoint` is asked for.
pub struct Wanted<'a> {
    pub domain: &'a str,
    /// `<domain>_<verb>`, as `.ai/engine/patterns/api.md` names an endpoint.
    pub name: &'a str,
    /// A POST that takes a request; a GET that takes none otherwise.
    pub post: bool,
    /// Under `/api/v1/`; `/api/v1/<domain>/<verb>` (kebab-case) when not given.
    pub path: Option<&'a str>,
    /// The live plan in `.ai/<category>/plans/` and its row that say when an AI may call it.
    pub plan: &'a str,
    pub row: &'a str,
}

fn pascal(name: &str) -> String {
    name.split('_')
        .map(|part| {
            let mut chars = part.chars();
            chars.next().map_or(String::new(), |first| {
                first.to_ascii_uppercase().to_string() + chars.as_str()
            })
        })
        .collect()
}

/// The text of the `use <krate>…;` statements in `text`, joined.
fn uses_of(text: &str, krate: &str) -> String {
    let mut found = String::new();
    let mut rest = text;
    let start = format!("use {krate}");
    while let Some(at) = rest.find(&start) {
        let after = &rest[at..];
        let end = after.find(';').map_or(after.len(), |end| end + 1);
        found.push_str(&after[..end]);
        rest = &after[end..];
    }
    found
}

/// `word` as the file can name it: bare when a `use <krate>` brings it in, else `qualified`.
fn named(text: &str, krate: &str, word: &str, qualified: &str) -> String {
    let uses = uses_of(text, krate);
    let ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let imported = uses.match_indices(word).any(|(at, _)| {
        !uses[..at].chars().next_back().is_some_and(ident)
            && !uses[at + word.len()..].chars().next().is_some_and(ident)
    });
    if imported {
        word.to_owned()
    } else {
        qualified.to_owned()
    }
}

/// Insert `insert` before the doc comments and attributes that lead the line at `at`.
fn before_item(text: &str, at: usize, insert: &str) -> String {
    let mut start = text[..at].rfind('\n').map_or(0, |n| n + 1);
    while let Some(prev_end) = start.checked_sub(1) {
        let prev_start = text[..prev_end].rfind('\n').map_or(0, |n| n + 1);
        let prev = text[prev_start..prev_end].trim_start();
        if prev.starts_with("///") || prev.starts_with("#[") {
            start = prev_start;
        } else {
            break;
        }
    }
    format!("{}{insert}{}", &text[..start], &text[start..])
}

fn refuse(message: String) -> Broken {
    Broken::one(message)
}

/// The domain's `model.rs` with the endpoint's wire types at its end.
fn model_with(model: &str, route: &str, types: &[(String, bool)]) -> String {
    let fresh = !model.contains("use serde") && !model.contains("use schemars");
    let mut out = model.trim_end().to_owned() + "\n";
    if fresh {
        out.push_str("\nuse schemars::JsonSchema;\nuse serde::{Deserialize, Serialize};\n");
    }
    let (ser, de, schema) = if fresh {
        (
            "Serialize".to_owned(),
            "Deserialize".to_owned(),
            "JsonSchema".to_owned(),
        )
    } else {
        (
            named(model, "serde", "Serialize", "serde::Serialize"),
            named(model, "serde", "Deserialize", "serde::Deserialize"),
            named(model, "schemars", "JsonSchema", "schemars::JsonSchema"),
        )
    };
    for (ty, input) in types {
        let what = if *input { "its request" } else { "its answer" };
        let deny = if *input {
            "#[serde(deny_unknown_fields)]\n"
        } else {
            ""
        };
        out.push_str(&format!(
            "\n/// `{route}`: {what}.\n\
#[derive(Debug, Clone, PartialEq, Eq, {ser}, {de}, {schema})]\n\
#[cfg_attr(feature = \"typescript\", derive(specta::Type))]\n{deny}pub struct {ty} {{}}\n"
        ));
    }
    out
}

/// The domain's `service.rs` with the endpoint's operation at its end.
fn service_with(service: &str, name: &str, answer: &str, request: Option<&str>) -> String {
    let constant = name.to_ascii_uppercase();
    let (takes, opens) = match request {
        Some(request) => (
            format!("request: super::model::{request}"),
            format!("    let super::model::{request} {{}} = request;\n"),
        ),
        None => (String::new(), String::new()),
    };
    service.trim_end().to_owned()
        + &format!(
            "\n\n/// [`{constant}`](super::http::{constant}).\n\
pub(crate) fn {name}({takes}) -> super::model::{answer} {{\n{opens}    super::model::{answer} {{}}\n}}\n"
        )
}

/// `http` with `verb` added to its `use axum::…routing…` import, when it has one to add to.
fn with_routing_import(http: &str, verb: &str) -> Option<String> {
    let start = http.find("use axum::")?;
    let end = start + http[start..].find(';')?;
    let statement = &http[start..end];
    if let Some(open) = statement.find("routing::{") {
        let at = start + open + "routing::{".len();
        return Some(format!("{}{verb}, {}", &http[..at], &http[at..]));
    }
    for other in ["get", "post", "put", "delete", "patch"] {
        let single = format!("routing::{other}");
        if let Some(found) = statement.find(&single) {
            let after = statement[found + single.len()..].chars().next();
            if after.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
                continue;
            }
            let at = start + found;
            return Some(format!(
                "{}routing::{{{other}, {verb}}}{}",
                &http[..at],
                &http[at + single.len()..]
            ));
        }
    }
    None
}

/// The domain's `http.rs` with the endpoint declared, listed, handled and routed.
fn http_with(
    http: &str,
    wanted: &Wanted,
    path: &str,
    answer: &str,
    request: Option<&str>,
) -> Result<String, Broken> {
    let name = wanted.name;
    let constant = name.to_ascii_uppercase();
    let file = format!("{DOMAINS}/{}/http.rs", wanted.domain);
    if http.contains(&format!("pub const {constant}:")) || http.contains(&format!("\"{name}\"")) {
        return Err(refuse(format!("{file} already declares `{name}`")));
    }
    let fresh = !http.contains("pub const ENDPOINTS");
    let verb = if wanted.post { "post" } else { "get" };
    let mut http = http.to_owned();
    if !fresh
        && named(&http, "axum", verb, "") != verb
        && let Some(imported) = with_routing_import(&http, verb)
    {
        http = imported;
    }
    let http = http.as_str();
    let (json, routing) = if fresh {
        ("Json".to_owned(), verb.to_owned())
    } else {
        (
            named(http, "axum", "Json", "axum::Json"),
            named(http, "axum", verb, &format!("axum::routing::{verb}")),
        )
    };
    if !fresh {
        for word in ["Endpoint", "HttpMethod", "Ai"] {
            if named(http, "devagotchi_contracts", word, "") != word {
                return Err(refuse(format!(
                    "{file} does not import `{word}` from devagotchi_contracts"
                )));
            }
        }
    }
    let (method, input, handler_takes, service_gets) = match request {
        Some(request) => (
            "Post",
            format!("Some(\"{request}\")"),
            format!("{json}(request): {json}<super::model::{request}>"),
            "request",
        ),
        None => ("Get", "None".to_owned(), String::new(), ""),
    };
    let declared = format!(
        "/// `{name}`: {} {path}.\n\
pub const {constant}: Endpoint = Endpoint {{\n    name: \"{name}\",\n    method: HttpMethod::{method},\n    path: \"{path}\",\n    input: {input},\n    output: \"{answer}\",\n    refusals: &[],\n    ai: Ai::Later(\"{} {}: no MCP tool calls it yet\"),\n    gate: None,\n}};\n\n",
        method.to_ascii_uppercase(),
        wanted.plan,
        wanted.row,
    );
    let handler = format!(
        "/// [`{constant}`].\n\
pub async fn {name}({handler_takes}) -> {json}<super::model::{answer}> {{\n    {json}(super::service::{name}({service_gets}))\n}}\n\n"
    );
    if fresh {
        return Ok(http.trim_end().to_owned()
            + &format!(
                "\n\nuse axum::{{Json, Router, routing::{verb}}};\n\
use devagotchi_contracts::{{Ai, Endpoint, HttpMethod}};\n\nuse crate::AppState;\n\n{declared}\
/// Every endpoint this domain serves, for the UI's generated client (`devtool/api-codegen`).\n\
pub const ENDPOINTS: &[Endpoint] = &[{constant}];\n\n{handler}\
pub(crate) fn routes() -> Router<AppState> {{\n    Router::new().route({constant}.path, {verb}({name}))\n}}\n"
            ));
    }
    let list = http
        .find("pub const ENDPOINTS")
        .ok_or_else(|| refuse(format!("{file} has no `pub const ENDPOINTS`")))?;
    let text = before_item(http, list, &declared);
    let list = text.find("pub const ENDPOINTS").unwrap_or(0);
    let open = list
        + text[list..]
            .find("&[")
            .ok_or_else(|| refuse(format!("{file}: ENDPOINTS is not `&[…]`")))?
        + 2;
    let close = open
        + text[open..]
            .find("];")
            .ok_or_else(|| refuse(format!("{file}: ENDPOINTS has no `];`")))?;
    let listed = text[open..close].trim_end().trim_end_matches(',');
    let text = format!("{}{listed}, {constant}{}", &text[..open], &text[close..]);
    let routes = text
        .find("fn routes(")
        .ok_or_else(|| refuse(format!("{file} has no `fn routes(`")))?;
    let text = before_item(&text, routes, &handler);
    let routes = text.find("fn routes(").unwrap_or(0);
    let router = routes
        + text[routes..]
            .find("Router::new()")
            .ok_or_else(|| refuse(format!("{file}: routes() does not start `Router::new()`")))?
        + "Router::new()".len();
    Ok(format!(
        "{}\n        .route({constant}.path, {routing}({name})){}",
        &text[..router],
        &text[router..]
    ))
}

/// `api/mod.rs` with the domain in `domains()` and `models`, when it is not yet.
fn api_with(api: &str, domain: &str) -> Result<String, Broken> {
    let mut text = api.to_owned();
    if !text.contains(&format!("crate::{domain}::http::ENDPOINTS")) {
        let list = text
            .find("pub fn domains()")
            .ok_or_else(|| refuse(format!("{API} has no `pub fn domains()`")))?;
        let close = list
            + text[list..]
                .find("\n    ]\n")
                .ok_or_else(|| refuse(format!("{API}: domains() does not end `    ]`")))?;
        text = format!(
            "{}\n        (\"{domain}\", crate::{domain}::http::ENDPOINTS),{}",
            &text[..close],
            &text[close..]
        );
    }
    if !text.contains(&format!("crate::{domain}::model as ")) {
        let line = format!("    pub use crate::{domain}::model as {domain};\n");
        let block = text
            .find("pub mod models {\n")
            .ok_or_else(|| refuse(format!("{API} has no `pub mod models {{`")))?
            + "pub mod models {\n".len();
        let end = block
            + text[block..]
                .find("\n}")
                .ok_or_else(|| refuse(format!("{API}: models has no closing `}}`")))?
            + 1;
        let mut at = end;
        let mut offset = block;
        for existing in text[block..end].split_inclusive('\n') {
            if existing.starts_with("    pub use ") && existing > line.as_str() {
                at = offset;
                break;
            }
            offset += existing.len();
        }
        text.insert_str(at, &line);
    }
    Ok(text)
}

/// api-codegen's registry with the endpoint's types registered under the domain.
fn codegen_with(codegen: &str, domain: &str, types: &[(String, bool)]) -> Result<String, Broken> {
    let arm = format!("        \"{domain}\" => {{");
    let registered: String = types
        .iter()
        .map(|(ty, _)| format!(".register::<{domain}::{ty}>()"))
        .collect();
    match codegen.find(&arm) {
        None => {
            let other = codegen
                .find("        other => Err(")
                .ok_or_else(|| refuse(format!("{CODEGEN} has no `other => Err(` arm")))?;
            Ok(format!(
                "{}{arm}\n            use devagotchi_hub::engine::api::models::{domain};\n            Ok(Registry::default(){registered})\n        }}\n{}",
                &codegen[..other],
                &codegen[other..]
            ))
        }
        Some(start) => {
            let body = &codegen[start..];
            let end = body.find("\n        }").unwrap_or(body.len());
            if !body[..end].contains(&format!(
                "use devagotchi_hub::engine::api::models::{domain};"
            )) {
                return Err(refuse(format!(
                    "{CODEGEN}: the `{domain}` arm does not use `devagotchi_hub::engine::api::models::{domain}`"
                )));
            }
            let at = start
                + body[..end].find("Registry::default()").ok_or_else(|| {
                    refuse(format!(
                        "{CODEGEN}: the `{domain}` arm has no `Registry::default()`"
                    ))
                })?
                + "Registry::default()".len();
            Ok(format!("{}{registered}{}", &codegen[..at], &codegen[at..]))
        }
    }
}

/// Whether any file of the hub merges the domain's routes.
fn mounted(root: &Path, domain: &str) -> bool {
    let wanted = format!("crate::{domain}::http::routes()");
    let mut folders = vec![root.join(DOMAINS)];
    while let Some(folder) = folders.pop() {
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|e| e == "rs")
                && std::fs::read_to_string(&path).is_ok_and(|text| text.contains(&wanted))
            {
                return true;
            }
        }
    }
    false
}

/// Write the endpoint `wanted` into its domain under `root` and register it. What was
/// written, and what is left to do by hand.
pub fn new_endpoint(root: &Path, wanted: &Wanted) -> Result<Vec<String>, Broken> {
    let domain = wanted.domain;
    let name = wanted.name;
    let folder = format!("{DOMAINS}/{domain}");
    for file in ["http.rs", "model.rs", "service.rs"] {
        if !root.join(&folder).join(file).is_file() {
            return Err(refuse(format!(
                "{folder}/{file} does not exist: `bebop new domain {domain}` writes a domain's files"
            )));
        }
    }
    let verb = name.strip_prefix(&format!("{domain}_")).unwrap_or("");
    if !valid_name(name) || verb.is_empty() {
        return Err(refuse(format!(
            "{name:?} is not an endpoint of {domain}: `{domain}_<verb>` in snake_case"
        )));
    }
    let path = match wanted.path {
        Some(path) if path.starts_with("/api/v1/") => path.to_owned(),
        Some(path) => return Err(refuse(format!("{path:?} is not under /api/v1/"))),
        None => format!(
            "/api/v1/{}/{}",
            domain.replace('_', "-"),
            verb.replace('_', "-")
        ),
    };
    if !wanted.plan.ends_with(".md") || wanted.plan.contains(['/', '\\']) {
        return Err(refuse(format!(
            "{:?} is not a plan's file name (`<name>.md`)",
            wanted.plan
        )));
    }
    let found = super::live_plan(root, wanted.plan).map_err(refuse)?;
    let plan = read(root, &found)?;
    if !plan
        .lines()
        .any(|line| line.starts_with(&format!("| {} |", wanted.row)))
    {
        return Err(refuse(format!("{found} has no row `{}`", wanted.row)));
    }
    let base = pascal(name);
    let answer = format!("{base}Answer");
    let request = wanted.post.then(|| format!("{base}Request"));
    let mut types = vec![(answer.clone(), false)];
    if let Some(request) = &request {
        types.insert(0, (request.clone(), true));
    }
    let mut writes: Writes = Vec::new();
    let http = format!("{folder}/http.rs");
    writes.push((
        http.clone(),
        http_with(
            &read(root, &http)?,
            wanted,
            &path,
            &answer,
            request.as_deref(),
        )?,
    ));
    let model = format!("{folder}/model.rs");
    writes.push((
        model.clone(),
        model_with(
            &read(root, &model)?,
            &format!("{} {path}", if wanted.post { "POST" } else { "GET" }),
            &types,
        ),
    ));
    let service = format!("{folder}/service.rs");
    writes.push((
        service.clone(),
        service_with(&read(root, &service)?, name, &answer, request.as_deref()),
    ));
    writes.push((API.to_owned(), api_with(&read(root, API)?, domain)?));
    writes.push((
        CODEGEN.to_owned(),
        codegen_with(&read(root, CODEGEN)?, domain, &types)?,
    ));
    if !mounted(root, domain) {
        let routes = read(root, MOUNT)?;
        let start = routes
            .find(MOUNT_ANCHOR)
            .ok_or_else(|| refuse(format!("{MOUNT} no longer has {MOUNT_ANCHOR:?}")))?;
        let at = start
            + routes[start..]
                .find("\n}")
                .ok_or_else(|| refuse(format!("{MOUNT}: routes() has no closing `}}`")))?;
        writes.push((
            MOUNT.to_owned(),
            format!(
                "{}\n        .merge(crate::{domain}::http::routes()){}",
                &routes[..at],
                &routes[at..]
            ),
        ));
    }
    let mut said = super::apply(root, writes)?;
    let types: Vec<&str> = types.iter().map(|(ty, _)| ty.as_str()).collect();
    said.push(format!(
        "next: give {} {} fields and {name} its work in {folder}/service.rs; run `cargo run -p \
devagotchi-api-codegen` and commit apps/web/src/api/generated/{}.ts; add its HTTP test in \
{folder}/tests/; list each refusal it answers with in `refusals`",
        types.join(" and "),
        if types.len() == 1 { "its" } else { "their" },
        domain.replace('_', "-"),
    ));
    Ok(said)
}
