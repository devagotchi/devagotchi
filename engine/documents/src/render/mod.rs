//! The render child: `devagotchi render` reads one job from stdin, runs it, writes one answer
//! to stdout, and exits (pattern D3). The broker starts it under a memory cap and a deadline
//! (`devagotchi-machine-engine`'s bounded child), so a hostile or huge file kills this
//! process, never the broker. Every format's read, write and edit runs here, one path for all.
//!
//! Owns: no state; one job per process.
//! Serves: `devagotchi render` ([`cli`]), hidden from the usage text: the broker runs it, not
//! a person. Jobs: [`Job::Probe`] (the crate's version, to check the child starts and
//! answers); the formats' jobs arrive with DOC2 to DOC4.
//! Settings: none; the deadline and memory are the broker's `documents` settings, applied
//! from outside the process.
//! Depends on: [`frame`] for the framing, `devagotchi-contracts` for the refusal codes;
//! stdin and stdout, here and in `crate::fonts` only (pattern D2).

pub mod frame;

use std::ffi::OsString;
use std::io::{Read, Write};
use std::process::ExitCode;

use serde::{Deserialize, Serialize};

/// One job the child runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "job", rename_all = "snake_case", deny_unknown_fields)]
pub enum Job {
    /// Answer [`Answer::Probe`] with this build's version: the child started, read a frame
    /// and wrote one.
    Probe {},
}

/// What the child answers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "answer", rename_all = "snake_case", deny_unknown_fields)]
pub enum Answer {
    /// The probe's answer.
    Probe { version: String },
    /// A coded refusal (`devagotchi-contracts`' document refusal codes): the job, or the
    /// frame it came in, could not be run.
    Refused { code: String, message: String },
}

/// Runs the job read from `input` and writes its answer to `output`. A frame that cannot be
/// read is answered with a refusal, never a panic. Fails only when the answer cannot be
/// written.
pub fn serve(input: &mut impl Read, output: &mut impl Write) -> std::io::Result<()> {
    let answer = match frame::read::<Job>(input) {
        Ok((job, files)) => run(job, files),
        Err(refused) => Answer::Refused {
            code: refused.code,
            message: refused.message,
        },
    };
    frame::write(output, &answer, &[])
}

fn run(job: Job, _files: Vec<(String, Vec<u8>)>) -> Answer {
    match job {
        Job::Probe {} => Answer::Probe {
            version: env!("CARGO_PKG_VERSION").into(),
        },
    }
}

/// `devagotchi render`: one job on stdin, one answer on stdout. It takes no arguments. Exit
/// 0 once an answer is written (a refusal is an answer), 64 for arguments, 74 when stdout
/// could not take the answer.
pub fn cli(args: Vec<OsString>) -> ExitCode {
    if !args.is_empty() {
        eprintln!(
            "devagotchi render: takes no arguments; the broker starts it with one job on stdin"
        );
        return ExitCode::from(64);
    }
    let mut input = std::io::stdin().lock();
    let mut output = std::io::stdout().lock();
    match serve(&mut input, &mut output) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("devagotchi render: the answer could not be written: {error}");
            ExitCode::from(74)
        }
    }
}

#[cfg(test)]
mod tests;
