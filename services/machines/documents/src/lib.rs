//! Devagotchi's document formats: PDF, Excel and Word read, written and edited as bytes in and
//! bytes out (`.ai/machines/patterns/documents.md`). This crate decides nothing about the machine
//! (pattern D2): no paths, grants or people. The broker resolves every path a job names,
//! passes the bytes in, and commits what comes back. Every job runs in the render child
//! (`render`), started by the broker under a memory cap and a deadline (pattern D3).
//!
//! Wiring only; each domain's front door says what it owns.

pub mod docx;
pub mod fonts;
pub mod markdown;
pub mod package;
pub mod pdf;
pub mod render;
pub mod xlsx;
