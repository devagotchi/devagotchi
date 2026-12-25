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

/// The gates' refusal codes are generated once, beside the domains' files, as the contracts declare
/// them (ADR 0027 point 1); a gated endpoint's constant carries its flag.
#[test]
fn the_gates_codes_are_the_contracts_and_a_gated_endpoint_says_its_flag() {
    let files = generate().unwrap();
    let gates = files
        .iter()
        .find(|file| file.path.ends_with("gates.ts"))
        .expect("gates.ts");
    assert!(gates.text.starts_with(HEADER));
    for refusal in devagotchi_contracts::GateRefusal::ALL {
        assert!(
            gates.text.contains(&format!(
                "export const {} = \"{}\";",
                refusal.code().to_ascii_uppercase(),
                refusal.code()
            )),
            "{}",
            refusal.code()
        );
    }
    for endpoint in devagotchi_hub::engine::api::endpoints() {
        let Some(flag) = endpoint.flag() else {
            continue;
        };
        assert!(
            files
                .iter()
                .any(|file| file.text.contains(&format!("  flag: \"{flag}\",\n"))),
            "{} carries its flag",
            endpoint.name
        );
    }
}

#[test]
fn every_domain_has_one_file_with_every_endpoint_typed() {
    let files: Vec<Generated> = generate()
        .unwrap()
        .into_iter()
        .filter(|file| {
            !file.path.ends_with("gates.ts")
                && !file.path.ends_with("access.ts")
                && !file.path.ends_with("deploy.ts")
        })
        .collect();
    let domains = devagotchi_hub::engine::api::domains();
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

// A stand-in for an endpoint that is also a tool, to show each refusal: its input types and
// their JSON Schemas, and the TypeScript the `endpoint` check reads names in.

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
        scope: Some("machines.manage"),
        effect: Effect::Write,
        anchor: "fixture.add.name",
    }),
    gate: None,
};

fn fixture_schemas() -> Schemas {
    let mut schemas = Schemas::new();
    schemas.insert("FixtureAdd".into(), || schemars::schema_for!(FixtureAdd));
    schemas.insert("FixtureHalf".into(), || schemars::schema_for!(FixtureHalf));
    schemas
}

/// Every endpoint that is also a tool classes every field of its input: the hub's, read through
/// each input's JSON Schema (`machines_add` the first), and the stand-in, classed whole.
#[test]
fn every_tool_endpoint_classes_every_field_of_its_input() {
    let mut tools = 0;
    for (domain, endpoints) in devagotchi_hub::engine::api::domains() {
        let registry = domains::registry(domain).unwrap();
        for each in endpoints {
            match ai::fields(each, &camel(each.name), &registry.schemas) {
                Ok(fields) => tools += usize::from(fields.is_some()),
                Err(error) => panic!("{domain}: {error}"),
            }
        }
    }
    assert!(tools > 0, "the hub has an endpoint that is also a tool");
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
    // A tool no API key may call carries no scope.
    let closed = Ai::Tool(AiFacet {
        scope: None,
        ..STAND_IN.ai.tool().unwrap()
    });
    assert_eq!(
        ai::literal(closed),
        "{ kind: \"tool\", tool: \"machine_add\", scope: null, effect: \"write\", anchor: \"fixture.add.name\" }"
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

// F3: one action, both drivers. The tool an endpoint also is takes the endpoint's input minus
// its `known` and `secret` fields, and no tool takes a `secret` field (`tools.rs`).

/// Every endpoint of the hub that is also a tool takes, as the MCP tool the hub serves, its
/// input without its `known` and `secret` fields, each field the same and required alike; and
/// no tool the hub serves takes a `secret` field.
#[test]
fn every_tool_takes_its_endpoints_input_minus_known_and_secret() {
    let served = devagotchi_hub::engine::api::tool_inputs();
    let mut problems = tools::secrets(&served);
    let mut checked = Vec::new();
    for (domain, endpoints) in devagotchi_hub::engine::api::domains() {
        let registry = domains::registry(domain).unwrap();
        for each in endpoints.iter().filter(|each| each.ai.tool().is_some()) {
            problems.extend(tools::problems(each, &registry.schemas, &served));
            checked.push(each.name);
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    assert!(checked.contains(&"machines_add"), "{checked:?}");
}

/// The stand-in's tool as it should be: `FixtureAdd` without `account`, which the hub fills.
#[allow(dead_code)]
#[derive(schemars::JsonSchema)]
struct FixtureTool {
    #[schemars(extend("x-field-class" = "ask"))]
    name: String,
    #[schemars(extend("x-field-class" = "ai"))]
    note: Option<String>,
}

/// A tool that leaves out a field the endpoint's AI fills.
#[allow(dead_code)]
#[derive(schemars::JsonSchema)]
struct FixtureName {
    #[schemars(extend("x-field-class" = "ask"))]
    name: String,
}

/// A tool whose `note` is not the endpoint's: required, and never null.
#[allow(dead_code)]
#[derive(schemars::JsonSchema)]
struct FixtureStrict {
    #[schemars(extend("x-field-class" = "ask"))]
    name: String,
    #[schemars(extend("x-field-class" = "ai"))]
    note: String,
}

/// An input with a field only the person fills, on the hub's own page.
#[allow(dead_code)]
#[derive(schemars::JsonSchema)]
struct FixtureKeyed {
    #[schemars(extend("x-field-class" = "ask"))]
    name: String,
    #[schemars(extend("x-field-class" = "secret"))]
    key: String,
}

/// `T` as `tools/list` sends a tool's input: rmcp drops the root's title and description, and
/// each surface leans it (`devagotchi_mcp::inputs::lean`).
fn served_as<T: schemars::JsonSchema>() -> serde_json::Map<String, serde_json::Value> {
    let mut schema = schemars::schema_for!(T).as_object().cloned().unwrap();
    schema.remove("title");
    schema.remove("description");
    devagotchi_mcp::inputs::lean(&mut schema);
    schema
}

/// The hub serving `machine_add` with `input`, and nothing else.
fn serving(input: serde_json::Map<String, serde_json::Value>) -> tools::Served {
    tools::Served::from([("machine_add".to_string(), input)])
}

#[test]
fn a_tool_takes_its_endpoints_input_minus_known_and_secret() {
    let schemas = fixture_schemas();
    let check = |input| tools::problems(&STAND_IN, &schemas, &serving(input));
    assert_eq!(check(served_as::<FixtureTool>()), Vec::<String>::new());
    assert_eq!(
        check(served_as::<FixtureAdd>()),
        vec![
            "fixture_add: its tool `machine_add` takes the field `account`, which is `known`, so \
             no tool takes it",
            "fixture_add: its tool `machine_add` requires {\"account\", \"name\"}, the endpoint's \
             input {\"name\"}",
        ]
    );
    assert_eq!(
        check(served_as::<FixtureName>()),
        vec!["fixture_add: its tool `machine_add` does not take the field `note`"]
    );
    let strict = check(served_as::<FixtureStrict>());
    assert_eq!(strict.len(), 2, "{strict:?}");
    assert!(
        strict[0].starts_with("fixture_add: its tool `machine_add` takes the field `note` as "),
        "{strict:?}"
    );
    assert!(
        strict[1].contains("requires {\"name\", \"note\"}"),
        "{strict:?}"
    );
    assert_eq!(
        tools::problems(&STAND_IN, &schemas, &tools::Served::new()),
        vec!["fixture_add: it is the MCP tool `machine_add`, which the hub does not serve"]
    );
    let not_a_tool = Endpoint {
        ai: Ai::PersonOnly("sign-in: only the person signs in"),
        ..STAND_IN
    };
    assert!(tools::problems(&not_a_tool, &schemas, &tools::Served::new()).is_empty());
}

#[test]
fn a_secret_field_is_never_in_a_tools_input() {
    let mut schemas = fixture_schemas();
    schemas.insert("FixtureKeyed".into(), || {
        schemars::schema_for!(FixtureKeyed)
    });
    let keyed = Endpoint {
        input: Some("FixtureKeyed"),
        ..STAND_IN
    };
    let fine = serving(served_as::<FixtureName>());
    assert!(tools::problems(&keyed, &schemas, &fine).is_empty());
    assert!(tools::secrets(&fine).is_empty());

    let leaked = serving(served_as::<FixtureKeyed>());
    assert_eq!(
        tools::problems(&keyed, &schemas, &leaked),
        vec![
            "fixture_add: its tool `machine_add` takes the field `key`, which is `secret`, so no \
             tool takes it",
            "fixture_add: its tool `machine_add` requires {\"key\", \"name\"}, the endpoint's \
             input {\"name\"}",
        ]
    );
    assert_eq!(
        tools::secrets(&leaked),
        vec!["machine_add: /properties/key is a secret field"]
    );
}

/// ADR 0027 point 2: every core endpoint carries who may call it, as the access matrix decides,
/// and the one answer's keys are the engine's: every permission, each flag the UI is given.
#[test]
fn every_endpoint_carries_its_decision_and_the_one_answers_keys_are_the_engines() {
    let files = generate().unwrap();
    for endpoint in devagotchi_hub::engine::api::endpoints() {
        let needs = devagotchi_hub::engine::api::needs(endpoint.name).unwrap();
        let constant = format!("export const {}: Endpoint<", camel(endpoint.name));
        let file = files
            .iter()
            .find(|file| file.text.contains(&constant))
            .unwrap();
        let from = file.text.find(&constant).unwrap();
        let declared = &file.text[from..];
        let declared = &declared[..=declared.find("\n};\n").unwrap()];
        assert!(
            declared.contains(&format!("  needs: \"{needs}\",\n")),
            "{}: {declared}",
            endpoint.name
        );
    }
    let access = files
        .iter()
        .find(|file| file.path.ends_with("access.ts"))
        .unwrap();
    for permission in devagotchi_hub::engine::api::permissions() {
        assert!(
            access.text.contains(&format!("\"{permission}\"")),
            "{permission}"
        );
    }
    for (key, kind) in devagotchi_hub::engine::api::ui_flags() {
        assert!(
            access.text.contains(&format!("  \"{key}\": \"{kind}\",\n")),
            "{key}"
        );
    }
}

#[test]
fn the_deploy_views_file_holds_the_runs_types_and_the_words_both_sides_compare() {
    use devagotchi_deploy::run::model;
    let file = generate()
        .unwrap()
        .into_iter()
        .find(|file| file.path.ends_with("deploy.ts"))
        .expect("the deploy view's types are generated");
    assert!(file.text.starts_with(HEADER));
    for name in [
        "RunView",
        "StepView",
        "ActInput",
        "Refusal",
        "Act",
        "Link",
        "UploadView",
    ] {
        assert!(
            file.text.contains(&format!("export type {name} ")),
            "{name} is generated"
        );
    }
    for (constant, value) in [
        ("VIEW_URI", model::VIEW_URI),
        ("RUN_SCHEMA", model::RUN_SCHEMA),
        ("WATCH_TOOL", model::WATCH_TOOL),
        ("ACT_TOOL", model::ACT_TOOL),
        ("GET_TOOL", model::GET_TOOL),
    ] {
        assert!(
            file.text
                .contains(&format!("export const {constant} = \"{value}\";")),
            "{constant} is the engine's"
        );
    }
}
