//! Documents on one of the user's machines (`read_pdf`, `write_pdf`, `edit_pdf` here; the Excel
//! three in `xlsx/`, the Word three in `docx/`; `.ai/machines/patterns/documents.md`): its broker
//! resolves every path the request names through its
//! grant, runs the job in its render child and commits the result; the hub names the machine
//! and passes each request on through `Hub::call`, which writes the one audit line. A
//! refusal carries `next` from the contracts' one table (`DocumentRefusal::of`), as the local
//! tools' do.
//!
//! # Owns
//!
//! Nothing: the jobs are the broker's (`services/machines/machine-engine/src/broker/documents/`).
//!
//! # Serves
//!
//! - MCP tools `read_pdf`, `write_pdf`, `edit_pdf` (`mcp`), merged in `Hub::machine_router`.
//! - `xlsx`: the Excel tools `read_xlsx`, `write_xlsx`, `edit_xlsx` (DOC3), a sub-domain.
//! - `docx`: the Word tools `read_docx`, `write_docx`, `edit_docx` (DOC4), a sub-domain.
//!
//! # Settings
//!
//! None. The bounds are the contracts' (`platform/contracts/src/documents/`), the render
//! deadline and memory the machine's (`documents` in its broker.json).
//!
//! # Depends on
//!
//! `crate::clients::mcp` (`Hub::call`). A hub with its own accounts runs them through the account
//! access admission (`mcp/callers/files`), as `read_file` and `write_file`: every path a job
//! names is declared and checked against the caller's grant, a write needs its guard and its
//! `idempotency_key`, and the broker keeps a receipt (pattern D10; the documents plan's DOC6).

mod docx;
mod mcp;
mod xlsx;

#[cfg(test)]
mod tests;
