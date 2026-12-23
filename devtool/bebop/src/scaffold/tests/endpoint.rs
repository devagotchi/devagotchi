//! A new endpoint: the first one of a domain fresh from the template (imports, `ENDPOINTS`,
//! `routes()`, the domain in `api::domains()`, `api::models`, api-codegen's registry and the
//! router), a second one beside it (listed, routed and registered beside the first, nothing
//! registered twice), and a refusal, with nothing written, of what it cannot write straight.

use std::fs;

use crate::scaffold::endpoint::{Wanted, new_endpoint};

const API: &str = "pub fn domains() -> Vec<(&'static str, &'static [Endpoint])> {\n    vec![\n        (\"knowledge\", crate::knowledge::http::ENDPOINTS),\n    ]\n}\n\npub mod models {\n    pub use crate::knowledge::model as knowledge;\n    pub use crate::tenancy::operator::model as tenancy;\n}\n";
const CODEGEN: &str = "pub fn registry(domain: &str) -> Result<Registry, String> {\n    match domain {\n        \"knowledge\" => {\n            use devagotchi_hub::api::models::knowledge;\n            Ok(Registry::default().register::<knowledge::KnowledgeAnswer>())\n        }\n        other => Err(format!(\"{other}\")),\n    }\n}\n";
const ROUTES: &str = "//! Typed routes.\n\npub(crate) fn routes() -> Router<AppState> {\n    Router::new()\n        .merge(crate::feedback::http::routes())\n}\n";

fn repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let put = |path: &str, text: &str| {
        let path = dir.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    };
    put(
        "engine/hub/src/shop/http.rs",
        "//! Shop's typed endpoints.\n",
    );
    put(
        "engine/hub/src/shop/model.rs",
        "//! Shop's types.\n//! No IO here.\n",
    );
    put("engine/hub/src/shop/service.rs", "//! Shop's operations.\n");
    put("engine/hub/src/api/mod.rs", API);
    put("devtool/api-codegen/src/domains.rs", CODEGEN);
    put("engine/hub/src/web/http.rs", ROUTES);
    put(crate::scaffold::TAXONOMY, super::TAXONOMY_TEXT);
    put(
        ".ai/commercial/plans/shop.md",
        "| Row | Task |\n|---|---|\n| S1 | the shop |\n",
    );
    dir
}

fn text(dir: &tempfile::TempDir, path: &str) -> String {
    fs::read_to_string(dir.path().join(path)).unwrap()
}

fn wanted<'a>(name: &'a str, post: bool) -> Wanted<'a> {
    Wanted {
        domain: "shop",
        name,
        post,
        path: None,
        plan: "shop.md",
        row: "S1",
    }
}

#[test]
fn a_domains_first_endpoint_brings_its_list_its_routes_and_its_registrations() {
    let dir = repo();
    let said = new_endpoint(dir.path(), &wanted("shop_list", false)).unwrap();
    assert_eq!(
        said.len(),
        7,
        "http, model, service, api, codegen, routes, next: {said:?}"
    );
    let http = text(&dir, "engine/hub/src/shop/http.rs");
    for part in [
        "use axum::{Json, Router, routing::get};",
        "use devagotchi_contracts::{Ai, Endpoint, HttpMethod};",
        "pub const SHOP_LIST: Endpoint = Endpoint {",
        "    method: HttpMethod::Get,\n    path: \"/api/v1/shop/list\",\n    input: None,\n    output: \"ShopListAnswer\",",
        "    ai: Ai::Later(\"shop.md S1: no MCP tool calls it yet\"),",
        "pub const ENDPOINTS: &[Endpoint] = &[SHOP_LIST];",
        "pub async fn shop_list() -> Json<super::model::ShopListAnswer> {\n    Json(super::service::shop_list())\n}",
        "    Router::new().route(SHOP_LIST.path, get(shop_list))",
    ] {
        assert!(http.contains(part), "http.rs lacks {part:?}:\n{http}");
    }
    let model = text(&dir, "engine/hub/src/shop/model.rs");
    assert!(
        model.contains("use serde::{Deserialize, Serialize};"),
        "{model}"
    );
    assert!(
        model.contains("#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]\n#[cfg_attr(feature = \"typescript\", derive(specta::Type))]\npub struct ShopListAnswer {}"),
        "{model}"
    );
    let service = text(&dir, "engine/hub/src/shop/service.rs");
    assert!(
        service.contains("pub(crate) fn shop_list() -> super::model::ShopListAnswer {\n    super::model::ShopListAnswer {}\n}"),
        "{service}"
    );
    let api = text(&dir, "engine/hub/src/api/mod.rs");
    assert!(api.contains("        (\"knowledge\", crate::knowledge::http::ENDPOINTS),\n        (\"shop\", crate::shop::http::ENDPOINTS),\n    ]"), "{api}");
    assert!(
        api.contains("    pub use crate::knowledge::model as knowledge;\n    pub use crate::shop::model as shop;\n    pub use crate::tenancy"),
        "in order among the models:\n{api}"
    );
    let codegen = text(&dir, "devtool/api-codegen/src/domains.rs");
    assert!(
        codegen.contains("        \"shop\" => {\n            use devagotchi_hub::api::models::shop;\n            Ok(Registry::default().register::<shop::ShopListAnswer>())\n        }\n        other =>"),
        "{codegen}"
    );
    assert_eq!(
        text(&dir, "engine/hub/src/web/http.rs"),
        ROUTES.replace(
            "routes())\n}",
            "routes())\n        .merge(crate::shop::http::routes())\n}"
        )
    );
}

#[test]
fn a_second_endpoint_is_listed_routed_and_registered_beside_the_first() {
    let dir = repo();
    new_endpoint(dir.path(), &wanted("shop_list", false)).unwrap();
    let api = text(&dir, "engine/hub/src/api/mod.rs");
    let routes = text(&dir, "engine/hub/src/web/http.rs");
    let said = new_endpoint(
        dir.path(),
        &Wanted {
            path: Some("/api/v1/shop/items"),
            ..wanted("shop_item_add", true)
        },
    )
    .unwrap();
    assert_eq!(said.len(), 6, "no new mount: {said:?}");
    let http = text(&dir, "engine/hub/src/shop/http.rs");
    for part in [
        "    method: HttpMethod::Post,\n    path: \"/api/v1/shop/items\",\n    input: Some(\"ShopItemAddRequest\"),\n    output: \"ShopItemAddAnswer\",",
        "&[SHOP_LIST, SHOP_ITEM_ADD];",
        "pub async fn shop_item_add(Json(request): Json<super::model::ShopItemAddRequest>) -> Json<super::model::ShopItemAddAnswer> {\n    Json(super::service::shop_item_add(request))\n}",
        "    Router::new()\n        .route(SHOP_ITEM_ADD.path, post(shop_item_add)).route(SHOP_LIST.path, get(shop_list))",
    ] {
        assert!(http.contains(part), "http.rs lacks {part:?}:\n{http}");
    }
    assert!(
        http.contains("use axum::{Json, Router, routing::{get, post}};"),
        "post joins the routing import:\n{http}"
    );
    assert!(
        http.find("pub const SHOP_ITEM_ADD").unwrap() < http.find("/// Every endpoint").unwrap(),
        "declared before the list and its docs"
    );
    let model = text(&dir, "engine/hub/src/shop/model.rs");
    assert_eq!(model.matches("use serde").count(), 1, "{model}");
    assert!(
        model.contains("#[serde(deny_unknown_fields)]\npub struct ShopItemAddRequest {}"),
        "{model}"
    );
    let service = text(&dir, "engine/hub/src/shop/service.rs");
    assert!(
        service.contains("pub(crate) fn shop_item_add(request: super::model::ShopItemAddRequest) -> super::model::ShopItemAddAnswer {\n    let super::model::ShopItemAddRequest {} = request;\n"),
        "{service}"
    );
    assert_eq!(
        text(&dir, "engine/hub/src/api/mod.rs"),
        api,
        "the domain is listed once"
    );
    assert_eq!(
        text(&dir, "engine/hub/src/web/http.rs"),
        routes,
        "mounted once"
    );
    let codegen = text(&dir, "devtool/api-codegen/src/domains.rs");
    assert!(
        codegen.contains("Ok(Registry::default().register::<shop::ShopItemAddRequest>().register::<shop::ShopItemAddAnswer>().register::<shop::ShopListAnswer>())"),
        "{codegen}"
    );
}

#[test]
fn a_new_endpoint_refuses_what_it_cannot_write_straight_and_writes_nothing() {
    let dir = repo();
    let before = text(&dir, "engine/hub/src/shop/http.rs");
    let refused = |w: Wanted| new_endpoint(dir.path(), &w).is_err();
    assert!(
        refused(Wanted {
            domain: "orders",
            ..wanted("orders_list", false)
        }),
        "no such domain"
    );
    assert!(refused(wanted("list_shop", false)), "not `<domain>_<verb>`");
    assert!(refused(wanted("shop_", false)), "no verb");
    assert!(
        refused(Wanted {
            path: Some("/shop/list"),
            ..wanted("shop_list", false)
        }),
        "outside /api/v1/"
    );
    assert!(
        refused(Wanted {
            row: "S9",
            ..wanted("shop_list", false)
        }),
        "no such row"
    );
    assert!(
        refused(Wanted {
            plan: "../shop.md",
            ..wanted("shop_list", false)
        }),
        "not a plan file"
    );
    assert_eq!(
        text(&dir, "engine/hub/src/shop/http.rs"),
        before,
        "nothing written"
    );
    assert_eq!(
        text(&dir, "engine/hub/src/api/mod.rs"),
        API,
        "nothing registered"
    );
    new_endpoint(dir.path(), &wanted("shop_list", false)).unwrap();
    assert!(refused(wanted("shop_list", false)), "declared already");
}
