//! The proof records and the command that makes them: every adapter's `proof.json` reads, names
//! its own adapter and releases it exactly when a run passed or the operator released it; a run
//! is recorded without the words that name the operator's domain; `devagotchi hub dns prove` and
//! `dns domain` read their command lines; a report says each step; and the run itself, against
//! every vendor's stand-in, makes, reads, changes and deletes one TXT record, touches nothing
//! else, and stops where a write is refused. No vendor is called.

use std::ffi::OsString;

use super::conformance::{DOMAIN, by_hand, lab};
use super::each;
use crate::deployment::dns::cli::DnsCommand;
use crate::deployment::dns::zone::proof::cli::{ProveCommand, report};
use crate::deployment::dns::zone::proof::model::{
    Outcome, Proof, Run, SCHEMA, Step, StepRun, released,
};
use crate::deployment::dns::zone::proof::service::{Asked, run};
use crate::deployment::dns::zone::{self, proofs};
use crate::engine::cli::Command;

fn parse(args: &[&str]) -> Result<Command, String> {
    crate::engine::cli::parse_args(args.iter().map(OsString::from)).map_err(|error| error.message)
}

#[test]
fn every_adapter_s_proof_record_reads_and_names_its_own_adapter() {
    for (id, text) in proofs() {
        let proof = Proof::read(id, text).unwrap_or_else(|why| panic!("{why}"));
        assert_eq!(proof.schema, SCHEMA, "{id}");
        // A checkout may hold it with CRLF (git's autocrlf); the repository holds it as written.
        assert!(text.ends_with('\n'), "{id}/proof.json ends in a newline");
        for run in &proof.runs {
            assert!(
                run.steps.iter().all(|step| step.words.is_empty()),
                "{id}: a recorded run keeps no words (they name the operator's domain)"
            );
            assert_eq!(
                run.passed,
                run.steps.iter().all(|step| step.outcome == Outcome::Done),
                "{id}"
            );
        }
        let provider = devagotchi_providers::find(devagotchi_providers::Kind::Dns, id).unwrap();
        assert_eq!(
            zone::tried(provider),
            proof.opens(),
            "{id}: its release is its record's"
        );
    }
}

#[test]
fn only_a_passing_run_or_the_operator_s_release_opens_an_adapter() {
    let run = |passed: bool| Run {
        on: "2026-12-24".into(),
        build: "main-abc1234".into(),
        steps: Step::ALL
            .iter()
            .map(|step| StepRun {
                step: *step,
                outcome: if passed || *step != Step::Delete {
                    Outcome::Done
                } else {
                    Outcome::Failed
                },
                words: format!("{} example.test", step.as_str()),
            })
            .collect(),
        passed,
    };
    let record = |runs: Vec<Run>| {
        serde_json::json!({ "schema": SCHEMA, "provider": "porkbun", "runs": runs }).to_string()
    };
    assert!(!released("porkbun", &record(vec![])));
    assert!(!released("porkbun", &record(vec![run(false).recorded()])));
    assert!(released(
        "porkbun",
        &record(vec![run(false), run(true).recorded()])
    ));
    assert!(
        !released("cloudflare", &record(vec![run(true)])),
        "another adapter's record"
    );
    assert!(!released("porkbun", "{}"), "a record that does not read");
    let kept = run(true).recorded();
    assert!(kept.steps.iter().all(|step| step.words.is_empty()));
}

#[test]
fn the_command_lines_read_as_their_usage_says() {
    assert_eq!(
        parse(&[
            "dns",
            "prove",
            "porkbun",
            "--domain",
            "example.test",
            "--stdin",
            "--json"
        ]),
        Ok(Command::Dns(DnsCommand::Prove(ProveCommand {
            provider: "porkbun".into(),
            domain: "example.test".into(),
            label: None,
            stdin: true,
            json: true,
        })))
    );
    for wrong in [
        &["dns", "prove", "porkbun"][..],
        &["dns", "prove", "--domain", "example.test"],
        &["dns", "prove", "porkbun", "--domain", "localhost"],
        &[
            "dns", "prove", "porkbun", "--domain", "a.test", "--token", "x",
        ],
        &["dns", "domain"],
        &["dns", "domain", "--name", "localhost"],
        &["dns", "domain", "--config", "relative.json"],
    ] {
        assert!(parse(wrong).is_err(), "{wrong:?}");
    }
    assert!(matches!(
        parse(&["dns", "domain", "--name", "example.test", "--json"]),
        Ok(Command::Dns(DnsCommand::Domain(_)))
    ));
}

#[test]
fn a_report_says_each_step_and_what_passing_means() {
    let provider = devagotchi_providers::find(devagotchi_providers::Kind::Dns, "porkbun").unwrap();
    let ran = Run {
        on: "2026-12-24".into(),
        build: "main-abc1234".into(),
        steps: vec![
            StepRun {
                step: Step::Zone,
                outcome: Outcome::Done,
                words: "Porkbun holds the zone example.test (active).".into(),
            },
            StepRun {
                step: Step::Create,
                outcome: Outcome::Failed,
                words: "Porkbun refused the credentials.".into(),
            },
            StepRun {
                step: Step::Read,
                outcome: Outcome::Skipped,
                words: String::new(),
            },
        ],
        passed: false,
    };
    let mut out = Vec::new();
    report(&mut out, provider, &ran, false).unwrap();
    let text = String::from_utf8(out).unwrap();
    assert!(text.contains("zone    done"), "{text}");
    assert!(
        text.contains("create  FAILED      Porkbun refused the credentials."),
        "{text}"
    );
    assert!(text.contains("read    not reached"), "{text}");
    assert!(text.contains("stays behind dns.untried_adapters"), "{text}");
    let mut out = Vec::new();
    report(&mut out, provider, &ran, true).unwrap();
    let json: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(json["provider"], "porkbun");
    assert_eq!(json["run"]["steps"][1]["outcome"], "failed");
}

#[tokio::test]
async fn each_adapter_creates_reads_changes_and_deletes_a_txt_record_as_its_proof_does() {
    each(|kit| async move {
        let lab = lab(kit).await;
        by_hand(&lab);
        let id = kit.id;
        let ran = run(Asked {
            zone: &lab.zone,
            domain: DOMAIN,
            label: None,
            build: "test",
            on: "2026-12-23",
        })
        .await;
        assert!(ran.passed, "{id}: {:?}", ran.steps);
        let at = format!(
            "{}.{DOMAIN}",
            crate::deployment::dns::zone::proof::model::LABEL
        );
        assert!(lab.vendor.at(&at).is_empty(), "{id}: nothing left at {at}");
        for change in lab.vendor.changes() {
            assert!(
                change.contains(&format!(" {at} ")),
                "{id}: only the label is touched: {change}"
            );
        }
        assert_eq!(
            lab.vendor.at(DOMAIN),
            ["A 203.0.113.7", "MX mail.example.net", "TXT v=spf1 -all"],
            "{id}: no other record is touched"
        );
    })
    .await;
}

#[tokio::test]
async fn a_proof_refused_at_its_create_stops_there_and_makes_nothing() {
    each(|kit| async move {
        let lab = lab(kit).await;
        let id = kit.id;
        let at = format!(
            "{}.{DOMAIN}",
            crate::deployment::dns::zone::proof::model::LABEL
        );
        lab.vendor.fail_writes_to(&at);
        let ran = run(Asked {
            zone: &lab.zone,
            domain: DOMAIN,
            label: None,
            build: "test",
            on: "2026-12-23",
        })
        .await;
        assert!(!ran.passed, "{id}");
        let outcomes: Vec<Outcome> = ran.steps.iter().map(|step| step.outcome).collect();
        use Outcome::{Done, Failed, Skipped};
        assert_eq!(
            outcomes,
            [Done, Failed, Skipped, Skipped, Skipped],
            "{id}: {:?}",
            ran.steps
        );
        assert!(
            ran.steps[1].words.contains(kit.failing),
            "{id}: the vendor's words: {}",
            ran.steps[1].words
        );
        assert!(lab.vendor.at(&at).is_empty(), "{id}");
    })
    .await;
}
