//! One proof run against a zone: find it, create a TXT record at the label, read it, change it,
//! delete it, and find nothing left there. A step that fails stops the run; what it made is
//! deleted before the run answers, and the words say whether that worked.

use super::model::{LABEL, Outcome, Run, Step, StepRun};
use crate::deployment::dns::zone::Zone;
use crate::deployment::dns::zone::model::{Found, NewRecord, Record, ZoneError, plain};

/// What a run is given: the zone's adapter, the domain to find its zone by, and the label the
/// TXT record goes under (none: [`LABEL`]).
pub struct Asked<'a> {
    pub zone: &'a Zone,
    pub domain: &'a str,
    pub label: Option<&'a str>,
    /// The hub's build, for the record.
    pub build: &'a str,
    /// The day, `YYYY-MM-DD`, for the record.
    pub on: &'a str,
}

/// The TXT records at `name` holding `value`, quoted or not (a vendor may answer either).
fn holding<'a>(records: &'a [Record], value: &str) -> Vec<&'a Record> {
    records
        .iter()
        .filter(|record| record.kind == "TXT" && record.content.trim_matches('"') == value)
        .collect()
}

/// The steps as they went, the rest skipped.
struct Report {
    steps: Vec<StepRun>,
}

impl Report {
    fn done(&mut self, step: Step, words: String) {
        self.steps.push(StepRun {
            step,
            outcome: Outcome::Done,
            words,
        });
    }

    fn failed(&mut self, step: Step, words: String) {
        self.steps.push(StepRun {
            step,
            outcome: Outcome::Failed,
            words,
        });
    }

    fn finish(mut self, asked: &Asked<'_>) -> Run {
        for step in Step::ALL {
            if !self.steps.iter().any(|taken| taken.step == step) {
                self.steps.push(StepRun {
                    step,
                    outcome: Outcome::Skipped,
                    words: String::new(),
                });
            }
        }
        let passed = self.steps.iter().all(|step| step.outcome == Outcome::Done);
        Run {
            on: asked.on.to_string(),
            build: asked.build.to_string(),
            steps: self.steps,
            passed,
        }
    }
}

/// A fresh value for the record, so a run never reads what an earlier one left.
fn value(round: &str) -> String {
    format!(
        "proof-{round}-{}",
        hex::encode(crate::engine::system::random::<6>())
    )
}

/// The run: each step said in the vendor's words when it fails, the record deleted whatever
/// happened after it was made.
pub async fn run(asked: Asked<'_>) -> Run {
    let mut report = Report { steps: Vec::new() };
    let zone = asked.zone;
    let provider = zone.provider_name().to_string();
    let found = match zone.find(asked.domain).await {
        Ok(Some(found)) => {
            report.done(
                Step::Zone,
                format!(
                    "{provider} holds the zone {} ({}).",
                    found.name, found.status
                ),
            );
            found
        }
        Ok(None) => {
            report.failed(
                Step::Zone,
                format!(
                    "{provider} holds no zone for {} that these credentials reach.",
                    asked.domain
                ),
            );
            return report.finish(&asked);
        }
        Err(error) => {
            report.failed(Step::Zone, error.message().to_string());
            return report.finish(&asked);
        }
    };
    let name = format!(
        "{}.{}",
        plain(asked.label.unwrap_or(LABEL)),
        plain(&found.name)
    );
    let first = value("a");
    let created = zone
        .create(
            &found,
            NewRecord {
                kind: "TXT",
                name: &name,
                content: &first,
            },
        )
        .await;
    if let Err(error) = created {
        report.failed(Step::Create, error.message().to_string());
        return report.finish(&asked);
    }
    report.done(Step::Create, format!("Created TXT {name} \"{first}\"."));
    let result = rest(zone, &found, &name, &first, &mut report).await;
    if let Err(made) = result {
        // A step after the create failed: take away what is there, and say whether that worked.
        let words = match clean(zone, &found, &name, &made).await {
            Ok(0) => " Nothing was left at the label.".to_string(),
            Ok(count) => format!(" The {count} record(s) it made there were deleted."),
            Err(error) => format!(
                " The record it made at {name} could not be deleted ({}): delete it at {provider}.",
                error.message()
            ),
        };
        if let Some(last) = report.steps.last_mut() {
            last.words.push_str(&words);
        }
    }
    report.finish(&asked)
}

/// Read, change, delete; on a failure, the values it may have left there.
async fn rest(
    zone: &Zone,
    found: &Found,
    name: &str,
    first: &str,
    report: &mut Report,
) -> Result<(), Vec<String>> {
    let records = zone.records(found, name).await.map_err(|error| {
        report.failed(Step::Read, error.message().to_string());
        vec![first.to_string()]
    })?;
    let Some(made) = holding(&records, first)
        .first()
        .map(|record| record.id.clone())
    else {
        report.failed(
            Step::Read,
            format!(
                "{name} does not hold the TXT record just created: it holds {}.",
                describe(&records)
            ),
        );
        return Err(vec![first.to_string()]);
    };
    report.done(Step::Read, format!("Read TXT {name} \"{first}\" back."));
    let second = value("b");
    zone.overwrite(
        found,
        &made,
        NewRecord {
            kind: "TXT",
            name,
            content: &second,
        },
    )
    .await
    .map_err(|error| {
        report.failed(Step::Change, error.message().to_string());
        vec![first.to_string(), second.clone()]
    })?;
    let records = zone.records(found, name).await.map_err(|error| {
        report.failed(Step::Change, error.message().to_string());
        vec![first.to_string(), second.clone()]
    })?;
    let changed = holding(&records, &second);
    if changed.len() != 1 || !holding(&records, first).is_empty() {
        report.failed(
            Step::Change,
            format!(
                "After the change {name} holds {}, not the one changed value.",
                describe(&records)
            ),
        );
        return Err(vec![first.to_string(), second]);
    }
    // A vendor that keeps record sets names a value by what it holds: the id is the new one.
    let id = changed[0].id.clone();
    report.done(
        Step::Change,
        format!("Changed it to \"{second}\" in place."),
    );
    zone.delete(found, &id).await.map_err(|error| {
        report.failed(Step::Delete, error.message().to_string());
        vec![second.clone()]
    })?;
    let records = zone.records(found, name).await.map_err(|error| {
        report.failed(Step::Delete, error.message().to_string());
        vec![second.clone()]
    })?;
    if !holding(&records, &second).is_empty() {
        report.failed(
            Step::Delete,
            format!("{name} still holds the record after its delete."),
        );
        return Err(vec![second]);
    }
    report.done(
        Step::Delete,
        format!("Deleted it; {name} holds no proof now."),
    );
    Ok(())
}

/// Every TXT record at `name` holding one of `values` deleted: how many there were.
async fn clean(
    zone: &Zone,
    found: &Found,
    name: &str,
    values: &[String],
) -> Result<usize, ZoneError> {
    let records = zone.records(found, name).await?;
    let left: Vec<String> = values
        .iter()
        .flat_map(|value| holding(&records, value))
        .map(|record| record.id.clone())
        .collect();
    for id in &left {
        zone.delete(found, id).await?;
    }
    Ok(left.len())
}

fn describe(records: &[Record]) -> String {
    if records.is_empty() {
        return "nothing".into();
    }
    records
        .iter()
        .map(|record| format!("{} {}", record.kind, record.content))
        .collect::<Vec<_>>()
        .join(", ")
}
