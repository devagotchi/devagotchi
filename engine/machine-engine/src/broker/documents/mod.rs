//! Document jobs (`read_pdf`, `write_pdf`, `edit_pdf`, `read_xlsx`, `write_xlsx`,
//! `edit_xlsx`, `read_docx`, `write_docx`, `edit_docx`; `.ai/machines/patterns/documents.md`): the
//! broker's half. Every path the request names is resolved through the grant and read
//! before the job starts (D2); the job runs in the render child (`devagotchi render`) under
//! the operator's `documents` bounds (D3); then the mutation gate is taken only to check
//! `expected_sha256` and commit through the file domain's atomic write (D6). The gate is
//! never held while a job renders, so a `write_file` during a render is not held up by it.
//!
//! Through an account's grant (`remote/files/jobs.rs`) the same job runs with a [`Granted`]:
//! every path it resolves is checked against the admitted call, and it ends with the grant's
//! authority. The paths a job names are found in `named.rs`.
//!
//! Owns: the render program the broker starts (its own binary, `render`; replaced in tests).
//! Serves: `Broker::on_documents`, from `Broker::handle` (and from `on_files` for `read_file`
//! and `get_file_info` on a document), and `Broker::on_documents_granted`; the PDF verbs are in
//! `pdf.rs`, the Excel verbs in `xlsx.rs`, the Word verbs in `docx.rs`, `read_file` and
//! `get_file_info` on a document in `shown.rs` (DOC7).
//! Settings: broker.json's `documents` (`enabled`, `deadline_ms`, `memory_mib`, `fonts_dirs`),
//! the operator's, read when the broker opens.
//! Depends on: `devagotchi-documents` (the frames, the jobs, markdown's image paths),
//! `crate::execution::run_bounded` (the bounded child), `crate::files` (`Scope::whole`,
//! `Scope::check_target`, `Scope::put`), and the broker's `MutationGate` (`files.rs`).

mod docx;
mod named;
mod pdf;
mod shown;
mod xlsx;

use super::*;
use crate::execution::{BoundedChild, BoundedFailure, run_bounded};
use crate::files::{Put, Scope};
use devagotchi_documents::render::{self, Answer, Job, Setup, frame};
pub(in crate::broker) use named::named_images;
use named::{answered, document, images, markdown_file, unchanged};
use std::ffi::OsString;

/// The program a document job runs: its path, its arguments and its whole environment.
type Program = (PathBuf, Vec<OsString>, Vec<(OsString, OsString)>);

/// The program document jobs run. `None` until an embedder or a test names one: the
/// broker's own binary, with `render` and an empty environment.
#[derive(Default)]
pub(super) struct Documents {
    program: Mutex<Option<Program>>,
}

/// What the render child's environment always holds, before the program's own. Typst
/// parallelises with rayon, whose pool starts a thread per core, and glibc gives each thread
/// its own malloc arena; under the address-space cap (Linux `RLIMIT_AS`) every thread's stack
/// and arena reserve address space, so on a many-core machine the pool could not start inside
/// a 1 GiB cap (seen in a Linux container: `ThreadPoolBuildError`, `EAGAIN`). Two workers and
/// two arenas keep a job inside its cap whatever the machine; a 21-page document takes well
/// under a second with them (`.ai/machines/archive/documents-plan.md`, DOC2).
const CHILD_ENV: [(&str, &str); 2] = [("RAYON_NUM_THREADS", "2"), ("MALLOC_ARENA_MAX", "2")];

/// Most bytes the child's answer may hold: a frame of the largest header and every file a
/// frame may carry. One more ends the child (`render_failed`).
const ANSWER_BYTES: usize =
    8 + frame::MAX_HEADER_BYTES as usize + frame::MAX_FRAME_FILE_BYTES as usize;

/// The check every path a job resolves passes, and every step it takes: the grant's.
pub(in crate::broker) type Permit = Arc<dyn Fn(Option<&Path>) -> BridgeResult<()> + Send + Sync>;

/// What an account's grant adds to a document job (`remote/files/jobs.rs`): `permit` checks
/// each path the job resolves against the admitted call, and that the grant still holds; the
/// job ends by `until`, when the grant's authority does.
#[derive(Clone)]
pub(in crate::broker) struct Granted {
    pub(in crate::broker) permit: Permit,
    pub(in crate::broker) until: Instant,
}

impl Granted {
    /// `permit` as a file scope's authority.
    fn authority(&self) -> &(dyn Fn(Option<&Path>) -> BridgeResult<()> + Sync) {
        authority_of(&self.permit)
    }
}

/// A permit as a file scope's authority (`Scope::authority`).
pub(in crate::broker) fn authority_of(
    permit: &Permit,
) -> &(dyn Fn(Option<&Path>) -> BridgeResult<()> + Sync) {
    &**permit
}

/// A request's render deadline: what it asked (within the contract's bounds), no longer than
/// the operator's `documents.deadline_ms`, nor than a grant's authority, counted from when the
/// request arrived.
struct Deadline {
    began: Instant,
    total: Duration,
    /// The grant's authority set `total`, not what was asked.
    by_authority: bool,
}

impl Deadline {
    fn left(&self) -> Duration {
        self.total.saturating_sub(self.began.elapsed())
    }
}

fn timed_out(deadline: &Deadline) -> BridgeError {
    BridgeError::new(
        REFUSAL_RENDER_TIMEOUT,
        format!(
            "the document job did not finish within its deadline ({} ms{}) and was stopped; nothing was changed",
            deadline.total.as_millis(),
            if deadline.by_authority {
                ", what was left of the grant's authority"
            } else {
                ""
            }
        ),
    )
}

fn failed(message: impl Into<String>) -> BridgeError {
    BridgeError::new(REFUSAL_RENDER_FAILED, message)
}

impl Broker {
    pub(super) async fn on_documents(&self, request: RequestBody) -> BridgeResult<ResponseBody> {
        self.document_job(request, None).await
    }

    /// A document job through an account's grant: every path it resolves is checked by
    /// `granted`, and it ends with the grant's authority.
    pub(in crate::broker) async fn on_documents_granted(
        &self,
        request: RequestBody,
        granted: Granted,
    ) -> BridgeResult<ResponseBody> {
        self.document_job(request, Some(&granted)).await
    }

    async fn document_job(
        &self,
        request: RequestBody,
        granted: Option<&Granted>,
    ) -> BridgeResult<ResponseBody> {
        let (what, done) = match request {
            RequestBody::PdfRead(input) => (
                "read_pdf",
                self.pdf_read(input, granted).await.map(ResponseBody::Pdf),
            ),
            RequestBody::PdfWrite(input) => (
                "write_pdf",
                self.pdf_write(input, granted)
                    .await
                    .map(ResponseBody::DocumentWritten),
            ),
            RequestBody::PdfEdit(input) => (
                "edit_pdf",
                self.pdf_edit(input, granted)
                    .await
                    .map(ResponseBody::DocumentWritten),
            ),
            RequestBody::XlsxRead(input) => (
                "read_xlsx",
                self.xlsx_read(input, granted).await.map(ResponseBody::Xlsx),
            ),
            RequestBody::XlsxWrite(input) => (
                "write_xlsx",
                self.xlsx_write(input, granted)
                    .await
                    .map(ResponseBody::DocumentWritten),
            ),
            RequestBody::XlsxEdit(input) => (
                "edit_xlsx",
                self.xlsx_edit(input, granted)
                    .await
                    .map(ResponseBody::DocumentWritten),
            ),
            RequestBody::DocxRead(input) => (
                "read_docx",
                self.docx_read(input, granted).await.map(ResponseBody::Docx),
            ),
            RequestBody::DocxWrite(input) => (
                "write_docx",
                self.docx_write(input, granted)
                    .await
                    .map(ResponseBody::DocumentWritten),
            ),
            RequestBody::DocxEdit(input) => (
                "edit_docx",
                self.docx_edit(input, granted)
                    .await
                    .map(ResponseBody::DocumentWritten),
            ),
            RequestBody::FileRead(input) if input.document().is_some() => (
                "read_file",
                self.file_shown(input, granted)
                    .await
                    .map(ResponseBody::Shown),
            ),
            RequestBody::FileInfo(input) if input.document().is_some() => (
                "get_file_info",
                self.file_facts(input, granted)
                    .await
                    .map(ResponseBody::Info),
            ),
            RequestBody::OperationStart(_)
            | RequestBody::OperationGet(_)
            | RequestBody::OperationRead(_)
            | RequestBody::OperationCancel(_)
            | RequestBody::OperationList(_)
            | RequestBody::OperationWait(_)
            | RequestBody::OperationsChanged(_)
            | RequestBody::FileRead(_)
            | RequestBody::FileList(_)
            | RequestBody::FileWrite(_)
            | RequestBody::FileEdit(_)
            | RequestBody::FileInfo(_)
            | RequestBody::FileMkdir(_)
            | RequestBody::FileMove(_)
            | RequestBody::FileDelete(_)
            | RequestBody::FileSearch(_)
            | RequestBody::ConfigGet(_)
            | RequestBody::ConfigSet(_)
            | RequestBody::ProcessList(_)
            | RequestBody::ProcessKill(_)
            | RequestBody::UrlRead(_)
            | RequestBody::OperationInput(_)
            | RequestBody::OperationResize(_)
            | RequestBody::BrokerCapabilities(_)
            | RequestBody::SearchStart(_)
            | RequestBody::SearchRead(_)
            | RequestBody::SearchStop(_)
            | RequestBody::SearchList(_)
            | RequestBody::FileChunkRead(_)
            | RequestBody::FileChunkWrite(_) => (
                "document request",
                Err(BridgeError::new("internal_error", "not a document request")),
            ),
        };
        if let Err(error) = &done {
            trace::refused(what, error);
        }
        done
    }

    /// Runs document jobs with `program`, `args` and `env` (after [`CHILD_ENV`]) instead of the
    /// broker's own binary with `render`: for a process whose binary is not `devagotchi` (a test, an
    /// embedder), which names one that serves `devagotchi_documents::render`.
    pub fn render_with(
        &self,
        program: PathBuf,
        args: Vec<OsString>,
        env: Vec<(OsString, OsString)>,
    ) {
        *self
            .shared
            .documents
            .program
            .lock()
            .expect("render program") = Some((program, args, env));
    }

    /// Refused when the operator switched document jobs off; otherwise the request's deadline.
    fn document_deadline(
        &self,
        asked_ms: u64,
        granted: Option<&Granted>,
    ) -> BridgeResult<Deadline> {
        let settings = &self.shared.config.documents;
        if !settings.enabled {
            return Err(BridgeError::new(
                "not_permitted",
                "this machine's operator switched document jobs off (documents.enabled in broker.json)",
            ));
        }
        let began = Instant::now();
        let asked = Duration::from_millis(render_deadline_ms(asked_ms).min(settings.deadline_ms));
        let left = granted.map(|granted| granted.until.saturating_duration_since(began));
        Ok(Deadline {
            began,
            total: left.map_or(asked, |left| asked.min(left)),
            by_authority: left.is_some_and(|left| left < asked),
        })
    }

    /// `work` on the blocking pool with this broker's file scope (and the grant's check),
    /// holding no gate: resolving and reading what a job names.
    async fn scoped<T, F>(&self, granted: Option<&Granted>, work: F) -> BridgeResult<T>
    where
        T: Send + 'static,
        F: FnOnce(&Scope<'_>) -> BridgeResult<T> + Send + 'static,
    {
        let workspace = self.shared.workspace.clone();
        let policy = self.shared.config.exec_policy;
        let granted = granted.cloned();
        tokio::task::spawn_blocking(move || {
            work(&Scope {
                workspace: &workspace,
                policy,
                authority: granted.as_ref().map(Granted::authority),
            })
        })
        .await
        .map_err(|error| BridgeError::new("internal_error", error.to_string()))?
    }

    /// The program, arguments and environment a job runs with.
    fn render_program(&self) -> BridgeResult<Program> {
        if let Some(chosen) = self
            .shared
            .documents
            .program
            .lock()
            .expect("render program")
            .clone()
        {
            return Ok(chosen);
        }
        let program = std::env::current_exe().map_err(|error| {
            failed(format!(
                "the broker cannot find its own program to render with: {error}"
            ))
        })?;
        Ok((program, vec![OsString::from("render")], Vec::new()))
    }

    /// What a job that sets text needs: the operator's added font directories (the pack
    /// itself is built into the render child), and today's date.
    fn setup(&self) -> Setup {
        let (year, month, day) = trace::today();
        Setup {
            fonts_dirs: self.shared.config.documents.fonts_dirs.clone(),
            today: devagotchi_documents::pdf::world::Day {
                year: year as i32,
                month: month as u8,
                day: day as u8,
            },
        }
    }

    /// `job` with `files`, run in the render child within what is left of `deadline`, under
    /// the operator's memory cap: its answer and the files it carries, or its refusal.
    async fn render(
        &self,
        program: &Program,
        job: &Job,
        files: &[(String, Vec<u8>)],
        deadline: &Deadline,
    ) -> BridgeResult<(Answer, Vec<(String, Vec<u8>)>)> {
        if files.len() > frame::MAX_FILES {
            return Err(BridgeError::new(
                REFUSAL_DOCUMENT_LIMIT,
                format!(
                    "the job names {} files; at most {} (MAX_FILES)",
                    files.len(),
                    frame::MAX_FILES
                ),
            ));
        }
        let total: u64 = files.iter().map(|(_, bytes)| bytes.len() as u64).sum();
        if total > frame::MAX_FRAME_FILE_BYTES {
            return Err(BridgeError::new(
                REFUSAL_DOCUMENT_TOO_LARGE,
                format!(
                    "the job's files hold {total} bytes; at most {} (MAX_FRAME_FILE_BYTES)",
                    frame::MAX_FRAME_FILE_BYTES
                ),
            ));
        }
        let named: Vec<(&str, &[u8])> = files
            .iter()
            .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
            .collect();
        let mut stdin = Vec::new();
        frame::write(&mut stdin, job, &named)
            .map_err(|error| failed(format!("the job could not be framed: {error}")))?;
        let left = deadline.left();
        if left.is_zero() {
            return Err(timed_out(deadline));
        }
        // The call's request id goes with the job, so the child's words carry it (D2).
        let request_id = devagotchi_diagnostics::trace::request_id()
            .map(|id| (OsString::from(REQUEST_ID_ENV), OsString::from(id)));
        let env: Vec<(OsString, OsString)> = CHILD_ENV
            .iter()
            .map(|(name, value)| (OsString::from(name), OsString::from(value)))
            .chain(request_id)
            .chain(program.2.iter().cloned())
            .collect();
        let started = Instant::now();
        let finished = run_bounded(BoundedChild {
            program: &program.0,
            args: &program.1,
            env: &env,
            stdin: &stdin,
            memory_bytes: self.shared.config.documents.memory_mib * 1024 * 1024,
            deadline: left,
            stdout_limit: ANSWER_BYTES,
        })
        .await;
        devagotchi_diagnostics::trace::record(Hop::since(HOP_RENDER, started.into_std()));
        tracing::debug!(target: "broker", tool = "render", ms = started.elapsed().as_secs_f64() * 1000.0, "render child");
        let finished = finished.map_err(|failure| match failure {
            BoundedFailure::Timeout => timed_out(deadline),
            BoundedFailure::Failed { code, stderr } => failed(format!(
                "the render child failed (exit {}), often past its memory cap of {} MiB: {}",
                code.map_or_else(|| "by a signal".to_owned(), |code| code.to_string()),
                self.shared.config.documents.memory_mib,
                trace::shorten(String::from_utf8_lossy(&stderr).trim().to_owned(), 400)
            )),
            BoundedFailure::OutputTooLarge => {
                failed("the render child answered more than a frame holds")
            }
            BoundedFailure::Start(why) => {
                failed(format!("the render child could not start: {why}"))
            }
            BoundedFailure::Broken(why) => failed(format!("the render child's pipes broke: {why}")),
        })?;
        let (answer, files) = frame::read::<Answer>(&mut finished.stdout.as_slice())?;
        match answer {
            Answer::Refused { code, message } => Err(BridgeError::new(&code, message)),
            answer => Ok((answer, files)),
        }
    }

    /// `put` committed under the mutation gate, which is taken only now, after the render,
    /// and under the grant's check when there is one.
    async fn commit(&self, put: Owned, granted: Option<&Granted>) -> BridgeResult<FileWritten> {
        let gate = self.mutation_gate(files::MUTATION_WAIT).await?;
        let workspace = self.shared.workspace.clone();
        let policy = self.shared.config.exec_policy;
        let granted = granted.cloned();
        tokio::task::spawn_blocking(move || {
            let _gate = gate;
            Scope {
                workspace: &workspace,
                policy,
                authority: granted.as_ref().map(Granted::authority),
            }
            .put(Put {
                path: &put.path,
                bytes: &put.bytes,
                existing: if put.replace {
                    crate::files::Existing::Replace
                } else {
                    crate::files::Existing::Refuse(put.hint)
                },
                expected_sha256: put.expected_sha256.as_deref(),
                create_dirs: false,
            })
        })
        .await
        .map_err(|error| BridgeError::new("internal_error", error.to_string()))?
    }
}

/// A whole-file commit with its own bytes and path, to move onto the blocking pool.
struct Owned {
    path: String,
    bytes: Vec<u8>,
    replace: bool,
    /// What an `already_exists` refusal says to do instead.
    hint: &'static str,
    expected_sha256: Option<String>,
}

/// The names `render` gives the frame's files, re-exported for the verbs.
use render::{
    DOCUMENT, EDIT, IMAGE, MARKDOWN, PICTURES, ROWS, SHEETS, SHOWN, SOURCE, image_file, pages_file,
};
