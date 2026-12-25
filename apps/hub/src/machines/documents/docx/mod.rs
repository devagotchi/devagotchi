//! Word documents on one of the user's machines (`read_docx`, `write_docx`, `edit_docx`;
//! `.ai/machines/patterns/documents.md`; the documents plan's DOC4): a sub-domain of `documents`, as
//! the Excel tools in `xlsx/` are. Its broker resolves every path the request names through
//! its grant, runs the job in its render child and commits the result; the hub names the
//! machine and passes each request on through `Hub::call`, which writes the one audit line. A
//! refusal carries `next` from the contracts' one table (`DocumentRefusal::of`), as the local
//! tools' do.
//!
//! # Owns
//!
//! Nothing: the jobs are the broker's (`services/machines/machine-engine/src/broker/documents/docx.rs`).
//!
//! # Serves
//!
//! - MCP tools `read_docx`, `write_docx`, `edit_docx` (`mcp`), merged in
//!   `Hub::machine_router`.
//!
//! # Settings
//!
//! None. The bounds are the contracts' (`platform/contracts/src/documents/`), the job's
//! deadline and memory the machine's (`documents` in its broker.json).
//!
//! # Depends on
//!
//! `crate::clients::mcp` (`Hub::call`), `super::mcp` (the refusal's next step). A hub with its own
//! accounts runs them through the account access admission (`mcp/callers/files`), as the
//! PDF and Excel tools: every path a job names is declared and checked against the caller's
//! grant, a write needs its guard and its `idempotency_key`, and the broker keeps a receipt
//! (pattern D10). A machine whose broker speaks remote file access 3 or older is refused
//! `machine_update_required` before anything is sent (`REMOTE_FILE_ACCESS_DOCX`).

mod mcp;
