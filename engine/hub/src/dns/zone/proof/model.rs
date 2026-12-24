//! A proof run and the record of an adapter's runs, as `zone/<vendor>/proof.json` keeps them and
//! `devagotchi hub dns prove --json` prints one. No IO here.

use serde::{Deserialize, Serialize};

/// The schema every `proof.json` carries.
pub const SCHEMA: &str = "devagotchi.dns-proof/v1";

/// The label a run's TXT record goes under, below the zone, unless the operator names another.
pub const LABEL: &str = "_dns-proof";

/// One adapter's record: when it was released without a run (the operator's choice, said with
/// why), and each run against the vendor's real service.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Proof {
    pub schema: String,
    /// The DNS catalog entry's id, the folder's name.
    pub provider: String,
    /// Opened on every build before any run passed, by the operator's choice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub released: Option<Released>,
    /// Each run against the vendor, oldest first.
    #[serde(default)]
    pub runs: Vec<Run>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Released {
    /// `YYYY-MM-DD`.
    pub on: String,
    pub why: String,
}

/// One run: when, on which build, and each step's outcome. It names no domain, account or
/// credential.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Run {
    /// `YYYY-MM-DD`.
    pub on: String,
    /// The hub's build that ran it (`DEVAGOTCHI_BUILD`).
    pub build: String,
    pub steps: Vec<StepRun>,
    /// Every step done, and nothing left at the label.
    pub passed: bool,
}

/// What a run does, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    /// Find the zone that holds the domain.
    Zone,
    /// Create the TXT record at the label.
    Create,
    /// Read it back, holding the value written.
    Read,
    /// Overwrite it with another value, and read that back.
    Change,
    /// Delete it, and find nothing left at the label.
    Delete,
}

impl Step {
    pub const ALL: [Step; 5] = [
        Step::Zone,
        Step::Create,
        Step::Read,
        Step::Change,
        Step::Delete,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Step::Zone => "zone",
            Step::Create => "create",
            Step::Read => "read",
            Step::Change => "change",
            Step::Delete => "delete",
        }
    }
}

/// How a step went.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Done,
    Failed,
    /// Not reached: a step before it failed.
    Skipped,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StepRun {
    pub step: Step,
    pub outcome: Outcome,
    /// What happened, in the vendor's words when it refused. No credential; the record's name
    /// and value only in the printed report, never in a `proof.json` (`Run::recorded`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub words: String,
}

impl Run {
    /// The run as `proof.json` keeps it: each step's outcome without its words, which name the
    /// operator's domain.
    pub fn recorded(&self) -> Run {
        Run {
            steps: self
                .steps
                .iter()
                .map(|step| StepRun {
                    words: String::new(),
                    ..step.clone()
                })
                .collect(),
            ..self.clone()
        }
    }
}

impl Proof {
    /// `text` as a proof record for `provider`: its schema, its folder's provider.
    pub fn read(provider: &str, text: &str) -> Result<Proof, String> {
        let proof: Proof = serde_json::from_str(text)
            .map_err(|error| format!("{provider}/proof.json does not read: {error}"))?;
        if proof.schema != SCHEMA || proof.provider != provider {
            return Err(format!(
                "{provider}/proof.json is not {SCHEMA} for {provider}"
            ));
        }
        Ok(proof)
    }

    /// Whether the adapter opens on every build: released by the operator, or a run passed.
    pub fn opens(&self) -> bool {
        self.released.is_some() || self.runs.iter().any(|run| run.passed)
    }
}

/// Whether `text`, `provider`'s `proof.json`, releases its adapter. A record that does not read
/// releases nothing (and fails the repository's tests).
pub fn released(provider: &str, text: &str) -> bool {
    Proof::read(provider, text).is_ok_and(|proof| proof.opens())
}
