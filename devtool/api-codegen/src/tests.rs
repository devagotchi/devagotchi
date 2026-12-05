use devagotchi_contracts::{Ai, AiFacet, Effect, HttpMethod};

use super::*;

/// The generated client on disk is the one the Rust makes now. To refresh it after changing
/// a wire type or an endpoint: `cargo run -p devagotchi-api-codegen`.
#[test]
fn the_generated_client_is_the_one_the_rust_makes() {
    let stale = stale(&root()).unwrap();
    assert!(
        stale.is_empty(),
        "stale: {stale:?}; run `cargo run -p devagotchi-api-codegen` and commit the result"
    );
}

#[test]
fn every_domain_has_one_file_with_every_endpoint_typed() {
    let files = generate().unwrap();
    let domains = devagotchi_hub::api::domains();
    assert_eq!(files.len(), domains.len());
    for ((domain, endpoints), file) in domains.iter().zip(&files) {
        assert!(file.text.starts_with(HEADER), "{domain}");
        for endpoint in *endpoints {
            assert!(
                file.text
                    .contains(&format!("export const {}: Endpoint<", camel(endpoint.name))),
                "{domain}: {}",
                endpoint.name
            );
            assert!(
                file.text
                    .contains(&format!("  ai: {},\n", ai::literal(endpoint.ai))),
                "{domain}: {} carries its ai",
                endpoint.name
            );
        }
    }
}

#[test]
fn names_become_camel_case() {
    assert_eq!(camel("connectors_list"), "connectorsList");
    assert_eq!(camel("machines_inspect_now"), "machinesInspectNow");
}

// A stand-in for an endpoint that is also a tool, until F3 declares the first real one: its
// input types and their JSON Schemas, and the TypeScript the `endpoint` check reads names in.

#[allow(dead_code)]
#[derive(schemars::JsonSchema)]
struct FixtureAdd {
    #[schemars(extend("x-field-class" = "known"))]
    account: String,
    #[schemars(extend("x-field-class" = "ask"))]
    name: String,
    #[schemars(extend("x-field-class" = "ai"))]
    note: Option<String>,
}

#[allow(dead_code)]
#[derive(schemars::JsonSchema)]
struct FixtureHalf {
    #[schemars(extend("x-field-class" = "ask"))]
    name: String,
    note: String,
}

const TYPES: &str = "export type FixtureAdd = {};\n\nexport type FixtureHalf = {};\n\nexport type FixtureAdded = {};\n";

const STAND_IN: Endpoint = Endpoint {
    name: "fixture_add",
    method: HttpMethod::Post,
    path: "/api/v1/fixture/add",
    input: Some("FixtureAdd"),
    output: "FixtureAdded",
    refusals: &["name_taken"],
    ai: Ai::Tool(AiFacet {
        tool: "machine_add",
        scope: "machines.manage",
        effect: Effect::Write,
        anchor: "fixture.add.name",
    }),
};

fn fixture_schemas() -> Schemas {
    let mut schemas = Schemas::new();
    schemas.insert("FixtureAdd".into(), || schemars::schema_for!(FixtureAdd));
    schemas.insert("FixtureHalf".into(), || schemars::schema_for!(FixtureHalf));
    schemas
}

/// Every endpoint that is also a tool classes every field of its input: the hub's, read through
/// each input's JSON Schema, and the stand-in, classed whole as F3's first tool will be.
#[test]
fn every_tool_endpoint_classes_every_field_of_its_input() {
    for (domain, endpoints) in devagotchi_hub::api::domains() {
        let registry = domains::registry(domain).unwrap();
        for each in endpoints {
            if let Err(error) = ai::fields(each, &camel(each.name), &registry.schemas) {
                panic!("{domain}: {error}");
            }
        }
    }
    assert!(
        ai::fields(&STAND_IN, "fixtureAdd", &fixture_schemas())
            .unwrap()
            .is_some()
    );
}

#[test]
fn a_tool_endpoint_carries_its_tool_and_its_field_classes() {
    let text = endpoint(&STAND_IN, TYPES, &fixture_schemas()).unwrap();
    assert!(
        text.contains("  ai: { kind: \"tool\", tool: \"machine_add\", scope: \"machines.manage\", effect: \"write\", anchor: \"fixture.add.name\" },\n"),
        "{text}"
    );
    assert!(
        text.contains("export const fixtureAddFields = { account: \"known\", name: \"ask\", note: \"ai\" } as const satisfies Record<keyof FixtureAdd, FieldClass>;\n"),
        "{text}"
    );
    assert_eq!(
        imports(&[STAND_IN]),
        "import type { Endpoint, FieldClass } from \"../call.ts\";"
    );
}

/// (d) of F2: the codegen refuses a tool whose input has a field without a class, naming the
/// endpoint, the tool, the input, the field and the attribute that fixes it.
#[test]
fn a_tool_endpoint_with_a_field_without_a_class_is_refused() {
    let half = Endpoint {
        input: Some("FixtureHalf"),
        ..STAND_IN
    };
    assert_eq!(
        endpoint(&half, TYPES, &fixture_schemas()).unwrap_err(),
        "fixture_add: it is the MCP tool `machine_add`, so every field of its input `FixtureHalf` \
         needs a class, and the field `note` has no class: give it \
         `#[schemars(extend(\"x-field-class\" = \"...\"))]` with known, ai, ask or secret"
    );
    let unregistered = Endpoint {
        input: Some("FixtureAdded"),
        ..STAND_IN
    };
    assert!(
        endpoint(&unregistered, TYPES, &fixture_schemas())
            .unwrap_err()
            .contains("its input `FixtureAdded` has no JSON Schema")
    );
}

#[test]
fn an_endpoint_that_is_not_a_tool_says_why_and_classes_nothing() {
    for (ai, literal) in [
        (
            Ai::PersonOnly("consent: only the person says \"yes\""),
            "{ kind: \"person_only\", why: \"consent: only the person says \\\"yes\\\"\" }",
        ),
        (
            Ai::Later("agenticff-factory-flow.md F3: C:\\path"),
            "{ kind: \"later\", why: \"agenticff-factory-flow.md F3: C:\\\\path\" }",
        ),
    ] {
        let not_a_tool = Endpoint { ai, ..STAND_IN };
        let text = endpoint(&not_a_tool, TYPES, &fixture_schemas()).unwrap();
        assert!(text.contains(&format!("  ai: {literal},\n")), "{text}");
        assert!(!text.contains("Fields"), "{text}");
        assert_eq!(
            imports(&[not_a_tool]),
            "import type { Endpoint } from \"../call.ts\";"
        );
    }
}
