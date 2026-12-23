use schemars::JsonSchema;

use super::*;

#[test]
fn each_method_is_its_http_name() {
    let all = [
        (HttpMethod::Get, "GET"),
        (HttpMethod::Post, "POST"),
        (HttpMethod::Put, "PUT"),
        (HttpMethod::Patch, "PATCH"),
        (HttpMethod::Delete, "DELETE"),
    ];
    for (method, name) in all {
        assert_eq!(method.as_str(), name);
    }
}

#[test]
fn each_ai_kind_and_effect_has_its_client_name() {
    let facet = AiFacet {
        tool: "machine_add",
        scope: Some("machines.manage"),
        effect: Effect::Write,
        anchor: "machines.add.name",
    };
    assert_eq!(Ai::Tool(facet).kind(), "tool");
    assert_eq!(Ai::Tool(facet).tool(), Some(facet));
    assert_eq!(Ai::PersonOnly("sign-in").kind(), "person_only");
    assert_eq!(Ai::PersonOnly("sign-in").tool(), None);
    assert_eq!(Ai::Later("plan.md F1: later").kind(), "later");
    assert_eq!(Ai::Later("plan.md F1: later").tool(), None);
    let effects = [
        (Effect::Read, "read"),
        (Effect::Write, "write"),
        (Effect::Irreversible, "irreversible"),
    ];
    for (effect, name) in effects {
        assert_eq!(effect.as_str(), name);
    }
}

/// An endpoint that is also a tool is audited under the tool's name, from either driver; any
/// other under its own.
#[test]
fn a_tool_endpoint_is_audited_under_its_tool_name() {
    let endpoint = Endpoint {
        name: "machines_add",
        method: HttpMethod::Post,
        path: "/api/v1/machines/add",
        input: Some("MachineAdd"),
        output: "MachineAdded",
        refusals: &[],
        ai: Ai::Tool(AiFacet {
            tool: "machine_add",
            scope: Some("machines.manage"),
            effect: Effect::Write,
            anchor: "machines.add.submit",
        }),
        gate: None,
    };
    assert_eq!(endpoint.audit_name(), "machine_add");
    for ai in [Ai::PersonOnly("sign-in"), Ai::Later("plan.md F1: later")] {
        assert_eq!(Endpoint { ai, ..endpoint }.audit_name(), "machines_add");
    }
}

#[test]
fn each_field_class_parses_from_its_name_and_nothing_else_does() {
    for class in FieldClass::ALL {
        assert_eq!(FieldClass::parse(class.as_str()), Some(class));
    }
    assert_eq!(FieldClass::parse("Ai"), None);
    assert_eq!(FieldClass::parse("password"), None);
    assert_eq!(FieldClass::parse(""), None);
}

/// Every class on a field, as an action's input carries them: an optional field and a field
/// whose type is a definition of its own keep their class too.
#[allow(dead_code)]
#[derive(JsonSchema)]
#[serde(deny_unknown_fields)]
struct Classed {
    #[schemars(extend("x-field-class" = "known"))]
    account: String,
    #[schemars(extend("x-field-class" = "ai"))]
    title: String,
    #[schemars(extend("x-field-class" = "ask"))]
    repo: Option<String>,
    #[schemars(extend("x-field-class" = "secret"))]
    key: Inner,
}

#[allow(dead_code)]
#[derive(JsonSchema)]
struct Inner {
    value: String,
}

#[test]
fn every_field_is_read_with_its_class_under_the_one_key() {
    let classes = field_classes(&schemars::schema_for!(Classed)).unwrap();
    let expected = [
        ("account", FieldClass::Known),
        ("key", FieldClass::Secret),
        ("repo", FieldClass::Ask),
        ("title", FieldClass::Ai),
    ];
    assert_eq!(
        classes.into_iter().collect::<Vec<_>>(),
        expected.map(|(field, class)| (field.to_string(), class))
    );
    // The attribute spells the key out; this is the key the reader looks for.
    let schema = schemars::schema_for!(Classed);
    assert!(
        schema
            .as_value()
            .pointer(&format!("/properties/title/{FIELD_CLASS_KEY}"))
            .is_some()
    );
}

#[allow(dead_code)]
#[derive(JsonSchema)]
struct HalfClassed {
    #[schemars(extend("x-field-class" = "ai"))]
    title: String,
    note: String,
}

#[test]
fn a_field_without_a_class_is_refused_by_name() {
    let error = field_classes(&schemars::schema_for!(HalfClassed)).unwrap_err();
    assert_eq!(
        error,
        FieldClassError::Unclassed {
            field: "note".into()
        }
    );
    assert!(error.to_string().contains("`note` has no class"), "{error}");
}

#[allow(dead_code)]
#[derive(JsonSchema)]
struct Misclassed {
    #[schemars(extend("x-field-class" = "password"))]
    key: String,
}

#[allow(dead_code)]
#[derive(JsonSchema)]
struct NotText {
    #[schemars(extend("x-field-class" = 1))]
    key: String,
}

#[test]
fn a_class_that_is_not_one_of_the_four_is_refused() {
    assert_eq!(
        field_classes(&schemars::schema_for!(Misclassed)).unwrap_err(),
        FieldClassError::Unknown {
            field: "key".into(),
            value: "\"password\"".into()
        }
    );
    assert_eq!(
        field_classes(&schemars::schema_for!(NotText)).unwrap_err(),
        FieldClassError::Unknown {
            field: "key".into(),
            value: "1".into()
        }
    );
}

#[allow(dead_code)]
#[derive(JsonSchema)]
struct Empty {}

#[test]
fn an_input_with_no_fields_has_none_to_class_and_a_non_object_is_refused() {
    assert!(
        field_classes(&schemars::schema_for!(Empty))
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        field_classes(&schemars::schema_for!(String)).unwrap_err(),
        FieldClassError::NotAnObject
    );
    assert_eq!(
        field_classes(&schemars::Schema::from(true)).unwrap_err(),
        FieldClassError::NotAnObject
    );
}

/// `needs_input` reads as the plan writes it (`agenticff-factory-flow.md` §3.3): its code, a
/// sentence, each need with its class by name and its choices only when it has some, the
/// page and the request.
#[test]
fn needs_input_reads_as_the_plan_writes_it() {
    let needs = NeedsInput::new(
        "I need the repository and your Lovable key.",
        vec![
            Need {
                field: "repo".into(),
                class: NeedClass::Ask,
                question: "Which repository?".into(),
                choices: Some(vec!["web".into(), "api".into()]),
            },
            Need {
                field: "lovable_key".into(),
                class: NeedClass::Secret,
                question: "Your Lovable API key".into(),
                choices: None,
            },
        ],
        "https://hub.example.org/input?request=in_1".into(),
        "in_1".into(),
    );
    assert_eq!(
        serde_json::to_value(&needs).unwrap(),
        serde_json::json!({
            "code": "needs_input",
            "message": "I need the repository and your Lovable key.",
            "needs": [
                { "field": "repo", "class": "ask", "question": "Which repository?",
                  "choices": ["web", "api"] },
                { "field": "lovable_key", "class": "secret", "question": "Your Lovable API key" },
            ],
            "next": "https://hub.example.org/input?request=in_1",
            "request": "in_1",
        })
    );
    assert_eq!(needs.code, NEEDS_INPUT);
    assert_eq!(NeedClass::Ask.field_class(), FieldClass::Ask);
    assert_eq!(NeedClass::Secret.field_class(), FieldClass::Secret);
}

/// A secret, as an AI sees it once set: that it is set, its label and when; no value.
#[test]
fn a_secret_set_is_seen_as_set_and_never_as_its_value() {
    let set = SecretSet::new("key", "Resend (email) key", "2026-12-05T10:00:00Z".into());
    assert_eq!(
        serde_json::to_value(&set).unwrap(),
        serde_json::json!({ "field": "key", "set": true, "label": "Resend (email) key",
                            "set_at": "2026-12-05T10:00:00Z" })
    );
    let schema = schemars::schema_for!(SecretSet);
    let fields: std::collections::BTreeSet<&str> = schema
        .as_value()
        .pointer("/properties")
        .and_then(serde_json::Value::as_object)
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(fields, ["field", "label", "set", "set_at"].into());
}
