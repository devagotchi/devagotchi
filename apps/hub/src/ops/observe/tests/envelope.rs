//! One envelope on every emitted record: the published JSON Schemas are the ones the types make,
//! and a signal and a daily report each validate against the envelope's schema and their own.
//! To change a contract, change its type, then write the files again with
//! `DEVAGOTCHI_WRITE_SCHEMAS=1 cargo test -p devagotchi-hub ops::observe::tests::envelope`.

use serde_json::Value;

use crate::clients::notify::signals::{self, Signal, Source};
use crate::ops::telemetry::model as report;

fn docs(path: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs")
        .join(path)
}

fn envelope_schema() -> Value {
    serde_json::to_value(schemars::schema_for!(devagotchi_contracts::Envelope)).unwrap()
}

/// `made` is what `path` publishes; written there first when asked to.
fn published(path: &str, made: &Value) {
    let path = docs(path);
    let text = serde_json::to_string_pretty(made).unwrap() + "\n";
    if std::env::var("DEVAGOTCHI_WRITE_SCHEMAS").is_ok() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &text).unwrap();
    }
    let kept = std::fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("{} is published", path.display()))
        .replace("\r\n", "\n");
    assert_eq!(kept, text, "{} is out of date", path.display());
}

#[test]
fn the_published_schemas_are_the_ones_the_types_make() {
    published("envelope/v1.schema.json", &envelope_schema());
    published("telemetry/v2.schema.json", &report::json_schema());
    published("signals/v1.schema.json", &signals::json_schema());
}

fn valid(schema: &Value, record: &Value) -> bool {
    jsonschema::options()
        .offline()
        .build(schema)
        .expect("a schema that compiles")
        .is_valid(record)
}

#[test]
fn every_emitted_record_carries_the_envelope_and_validates_against_its_schemas() {
    let origin = devagotchi_contracts::Origin {
        hub: Some("0123456789abcdef0123456789abcdef".into()),
        edition: Some(devagotchi_contracts::Edition::SelfHosted),
        build: "main-9e38f47".into(),
        channel: "main".into(),
    };
    let signal = serde_json::to_value(Signal::new(
        "audit:7:0123456789abcdef".into(),
        Source::Audit,
        "tool.read_file".into(),
        1_766_400_000_000,
    ))
    .unwrap();
    let made = report::make(
        report::Making {
            id: "ab".repeat(16),
            day: "2026-12-21",
            now: 1_766_400_000,
            origin: &origin,
            host: report::this_host(0, 1_766_400_000),
        },
        &report::Made::default(),
        &Default::default(),
    );
    let made = serde_json::to_value(&made).unwrap();
    let envelope = envelope_schema();
    for (name, record, own) in [
        ("signal", &signal, signals::json_schema()),
        ("report", &made, report::json_schema()),
    ] {
        assert!(
            valid(&envelope, record),
            "the {name} carries the envelope: {record}"
        );
        assert!(
            valid(&own, record),
            "the {name} is its own contract: {record}"
        );
        for field in [
            "schema", "id", "source", "kind", "at_ms", "build", "channel",
        ] {
            assert!(
                record.get(field).is_some(),
                "the {name}'s {field}: {record}"
            );
        }
    }
    // The report requires what every hub sends, and takes no other field.
    let own = report::json_schema();
    let mut extra = made.clone();
    extra["hostname"] = "laptop-of-sam".into();
    assert!(
        !valid(&own, &extra),
        "no field beside the envelope's and the report's"
    );
    let mut anonymous = made.clone();
    anonymous.as_object_mut().unwrap().remove("hub");
    assert!(
        !valid(&own, &anonymous),
        "a report always names its install"
    );
    // A signal of version 1 from before the envelope still reads: the new keys are optional.
    let mut older = signal.clone();
    for key in ["hub", "edition", "build", "channel"] {
        older.as_object_mut().unwrap().remove(key);
    }
    assert!(valid(&signals::json_schema(), &older), "{older}");
}
