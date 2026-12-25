//! Document jobs and search sessions through an account's grant: remote file access 2 to 5
//! (`REMOTE_FILE_ACCESS_JOBS`, `REMOTE_FILE_ACCESS_XLSX`, `REMOTE_FILE_ACCESS_DOCX`,
//! `REMOTE_FILE_ACCESS_DOCUMENT_FILES`; the documents plan's DOC6, DOC3, DOC4 and DOC7, the
//! parity plan's P13). `read_file` and `get_file_info` on a document are admitted as the read
//! of their one path they are, and run in the render child.
//!
//! Each is admitted as a file operation is (`admit`: the grant, the retry key, a receipt in the
//! journal), then runs as the same request runs locally: a document job in the render child,
//! every path it resolves checked by the grant and the gate taken only to commit (pattern
//! D3); a search session's step through the broker's own searches, as its caller's account.
//! What a request names in turn is named to the grant before it is admitted ([`Named`]): a
//! markdown's images, a session's root. A held search keeps running between calls, as it does
//! locally, without the grant's authority; what it found is shown only through a `search_read`,
//! which is admitted again each time, so a grant revoked meanwhile refuses the next read.
//!
//! Owns: no state of its own; receipts are the journal's (`journal/files`).
//! Serves: `Broker::execute_files` for invocations of version 2, and `Broker::prepare_files`'s
//! named paths.
//! Settings: the operator's `documents` bounds; the authority's lifetime ends every job.
//! Depends on: `broker/documents` (`Granted`, `named_images`), `broker/searches`
//! (`on_searches`), and this module's `admit`, `checker` and `journal`.
use super::super::super::documents::{Granted, Permit, named_images};
use super::*;

/// The paths an invocation's files name in turn, and the searches those roots belong to.
#[derive(Default)]
pub(super) struct Named {
    pub(super) paths: Vec<String>,
    /// For `search_read`, `search_stop` and `search_list`: the sessions named.
    searches: Vec<String>,
}

fn no_such_search() -> BridgeError {
    BridgeError::new(
        "search_not_found",
        "No search has this ID for this account here: it was never started, its broker restarted, or it was dropped after 5 minutes nobody read it. search_list shows the searches held",
    )
}

/// What a mutation's receipt keeps (`journal`): its outcome, less any read contents (the
/// journal keeps none). Drawing a page image makes `read_pdf` a mutation whose answer holds
/// the pages' text: its receipt keeps the image written and how far the reading went, so a
/// retry answers with that and no text; read the pages again for it.
pub(super) fn receipt(outcome: &FileOutcome) -> FileOutcome {
    match outcome {
        FileOutcome::Ok(ResponseBody::Pdf(content)) => {
            FileOutcome::Ok(ResponseBody::Pdf(PdfContent {
                pages: Vec::new(),
                title: None,
                author: None,
                ..content.clone()
            }))
        }
        other => other.clone(),
    }
}

impl Broker {
    /// What the files an invocation names name in turn: a document request's markdown images
    /// (a `write_pdf` source file is read for them), a session step's root. `preparing`: a
    /// `search_list` with no search to name is refused [`REFUSAL_NO_SEARCHES_HELD`], since a
    /// list of no roots asks the grant for no path.
    pub(super) async fn named(
        &self,
        invocation: &FileInvocation,
        caller: &Caller,
        preparing: bool,
    ) -> BridgeResult<Named> {
        let FileIntent::Operation { operation } = &invocation.intent else {
            return Ok(Named::default());
        };
        match operation {
            // A markdown's images: a PDF's, an inserted page's, a Word document's.
            FileOperation::PdfWrite(_) | FileOperation::PdfEdit(_) | FileOperation::DocxWrite(_) => {
                let request = operation.clone().request();
                let workspace = self.shared.workspace.clone();
                let policy = self.shared.config.exec_policy;
                let paths = tokio::task::spawn_blocking(move || {
                    named_images(
                        &Scope {
                            workspace: &workspace,
                            policy,
                            authority: None,
                        },
                        &request,
                    )
                })
                .await
                .map_err(|e| denied("internal_error", &e.to_string()))??;
                Ok(Named {
                    paths,
                    searches: Vec::new(),
                })
            }
            FileOperation::SearchRead(SearchReadInput { search_id, .. })
            | FileOperation::SearchStop(SearchStopInput { search_id, .. }) => {
                let session = self
                    .sessions(caller)
                    .await?
                    .into_iter()
                    .find(|session| &session.search_id == search_id)
                    .ok_or_else(no_such_search)?;
                Ok(Named {
                    paths: vec![session.path],
                    searches: vec![session.search_id],
                })
            }
            FileOperation::SearchList(_) => {
                let sessions = self.sessions(caller).await?;
                if sessions.is_empty() && preparing {
                    return Err(BridgeError::new(
                        REFUSAL_NO_SEARCHES_HELD,
                        "this account holds no search on this machine; search_start starts one",
                    ));
                }
                Ok(Named {
                    paths: sessions.iter().map(|s| s.path.clone()).collect(),
                    searches: sessions.into_iter().map(|s| s.search_id).collect(),
                })
            }
            FileOperation::Read(_)
            | FileOperation::List(_)
            | FileOperation::Info(_)
            | FileOperation::Search(_)
            | FileOperation::Write(_)
            | FileOperation::Edit(_)
            | FileOperation::Mkdir(_)
            | FileOperation::Move(_)
            | FileOperation::Delete(_)
            | FileOperation::PdfRead(_)
            // An Excel job names no file beyond what its input names (`FileOperation::paths`).
            | FileOperation::XlsxRead(_)
            | FileOperation::XlsxWrite(_)
            | FileOperation::XlsxEdit(_)
            // A Word read or edit names no file beyond its input's.
            | FileOperation::DocxRead(_)
            | FileOperation::DocxEdit(_)
            | FileOperation::SearchStart(_)
            // A chunk names only its own file.
            | FileOperation::ChunkRead(_)
            | FileOperation::ChunkWrite(_) => Ok(Named::default()),
        }
    }

    /// The searches `caller`'s account holds here, as `search_list` shows them.
    async fn sessions(&self, caller: &Caller) -> BridgeResult<Vec<SearchSummary>> {
        match self
            .on_searches(RequestBody::SearchList(SearchListInput {
                caller: Some(caller.clone()),
            }))
            .await?
        {
            ResponseBody::Searches(list) => Ok(list.searches),
            other => Err(denied(
                "internal_error",
                &format!("search_list answered {}", other.kind()),
            )),
        }
    }

    /// A version 2 invocation: admitted, run and journaled in a task of its own, so a dropped
    /// transport wait cannot drop a pending mutation between those steps.
    pub(super) async fn execute_job(
        &self,
        authority: GrantAuthority,
        invocation: FileInvocation,
        checked: Checked,
    ) -> BridgeResult<RemoteReply> {
        let broker = Broker {
            shared: Arc::clone(&self.shared),
        };
        tokio::spawn(async move { broker.job(authority, invocation, checked).await })
            .await
            .map_err(|e| denied("internal_error", &e.to_string()))?
    }

    async fn job(
        &self,
        authority: GrantAuthority,
        invocation: FileInvocation,
        checked: Checked,
    ) -> BridgeResult<RemoteReply> {
        let caller = caller(&authority.binding.origin, &checked.actor)?;
        let named = self.named(&invocation, &caller, false).await?;
        if Instant::now() >= checked.deadline {
            return Err(denied(
                "authority_expired",
                "file authority expired while waiting",
            ));
        }
        let (id, call) = match admit(
            &self.shared,
            &authority,
            &invocation,
            &named.paths,
            &checked,
        )? {
            Admission::Replayed(reply) => return Ok(reply),
            Admission::Admitted { id, call } => (id, call),
        };
        let level = call.level;
        let permit = checker(
            Arc::clone(&self.shared),
            authority.clone(),
            call,
            invocation.action(),
            checked.deadline,
        );
        let outcome = match self
            .run_job(
                &authority,
                &invocation,
                &named,
                &checked,
                &caller,
                &permit,
                level,
            )
            .await
        {
            Ok(response) => FileOutcome::Ok(response),
            Err(error) => FileOutcome::Error(error),
        };
        journal(&self.shared, &authority, checked.mutation, &outcome)?;
        // As for a file read: nothing read is disclosed through an authority that ended.
        if !checked.mutation {
            permit(None)?;
        }
        Ok(RemoteReply::FileExecuted {
            operation_id: id,
            outcome,
            replayed: false,
        })
    }

    #[allow(clippy::too_many_arguments)]
    async fn run_job(
        &self,
        authority: &GrantAuthority,
        invocation: &FileInvocation,
        named: &Named,
        checked: &Checked,
        caller: &Caller,
        permit: &Permit,
        level: GrantLevel,
    ) -> BridgeResult<ResponseBody> {
        permit(None)?;
        let files = Scope {
            workspace: &self.shared.workspace,
            policy: self.shared.config.exec_policy,
            authority: None,
        };
        let (_, digest) = files.project(
            invocation,
            &named.paths,
            level,
            &self.shared.config_identity,
        )?;
        if digest != authority.binding.input_sha256 {
            return Err(denied("authority_mismatch", "file paths changed before IO"));
        }
        let mut request = checked.operation.clone().request();
        match &checked.operation {
            FileOperation::PdfRead(_)
            | FileOperation::PdfWrite(_)
            | FileOperation::PdfEdit(_)
            | FileOperation::XlsxRead(_)
            | FileOperation::XlsxWrite(_)
            | FileOperation::XlsxEdit(_)
            | FileOperation::DocxRead(_)
            | FileOperation::DocxWrite(_)
            | FileOperation::DocxEdit(_) => {
                self.on_documents_granted(
                    request,
                    Granted {
                        permit: Arc::clone(permit),
                        until: checked.deadline,
                    },
                )
                .await
            }
            // `read_file` and `get_file_info` on a document (version 5).
            FileOperation::Read(_) | FileOperation::Info(_)
                if checked.operation.version() > REMOTE_FILE_ACCESS_FIRST =>
            {
                self.on_documents_granted(
                    request,
                    Granted {
                        permit: Arc::clone(permit),
                        until: checked.deadline,
                    },
                )
                .await
            }
            FileOperation::SearchStart(_)
            | FileOperation::SearchRead(_)
            | FileOperation::SearchStop(_)
            | FileOperation::SearchList(_) => {
                request.set_caller(caller);
                match self.on_searches(request).await? {
                    // Only the sessions whose roots the grant was asked for.
                    ResponseBody::Searches(mut list) => {
                        list.searches
                            .retain(|session| named.searches.contains(&session.search_id));
                        Ok(ResponseBody::Searches(list))
                    }
                    answer => Ok(answer),
                }
            }
            FileOperation::Read(_)
            | FileOperation::List(_)
            | FileOperation::Info(_)
            | FileOperation::Search(_)
            | FileOperation::Write(_)
            | FileOperation::Edit(_)
            | FileOperation::Mkdir(_)
            | FileOperation::Move(_)
            | FileOperation::Delete(_)
            | FileOperation::ChunkRead(_)
            | FileOperation::ChunkWrite(_) => Err(denied(
                "internal_error",
                "a plain file operation is not a job",
            )),
        }
    }
}
