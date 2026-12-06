//! Export canonical Rust DTO schemas without opening a broker or journal.

use devagotchi_contracts::{
    BridgeError, BrokerCapabilities, CapabilitiesInput, ChangesInput, Chunk, ChunkReadInput,
    ChunkWriteInput, ChunkWritten, ConfigGetInput, ConfigSetInput, ConfigView, DirectoryInput,
    DocumentRefusal, DocumentShown, DocumentWritten, DocxContent, DocxEditInput, DocxReadInput,
    DocxWriteInput, FileContent, FileDeleteInput, FileDeleted, FileEditInput, FileInfo,
    FileInfoInput, FileListInput, FileListing, FileMoveInput, FileReadInput, FileSearchInput,
    FileWriteInput, FileWritten, GetInput, HeartbeatOutput, InputSent, ListInput, OperationView,
    OperationsPage, OutputPage, PdfContent, PdfEditInput, PdfReadInput, PdfWriteInput,
    ProcessKillInput, ProcessKilled, ProcessListInput, ProcessPage, ReadInput, ResizeInput,
    Revision, SearchList, SearchListInput, SearchPage, SearchReadInput, SearchResults,
    SearchStartInput, SearchStopInput, SendInput, StartInput, StartOutput, UrlContent,
    UrlReadInput, WaitInput, XlsxContent, XlsxEditInput, XlsxReadInput, XlsxWriteInput,
};
use schemars::{JsonSchema, generate::SchemaSettings};
use serde_json::Value;
use std::io::Write;
use std::path::PathBuf;

/// Export-only schema root. These fields reference canonical Rust DTOs and are
/// not a broker request or a second set of independently authored contracts.
#[allow(dead_code)]
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
struct BrokerContracts {
    start_input: StartInput,
    send_input: SendInput,
    resize_input: ResizeInput,
    input_sent: InputSent,
    heartbeat_output: HeartbeatOutput,
    get_input: GetInput,
    read_input: ReadInput,
    list_input: ListInput,
    wait_input: WaitInput,
    changes_input: ChangesInput,
    revision: Revision,
    start_output: StartOutput,
    operation_view: OperationView,
    output_page: OutputPage,
    operations_page: OperationsPage,
    file_read_input: FileReadInput,
    file_content: FileContent,
    file_list_input: FileListInput,
    file_listing: FileListing,
    file_write_input: FileWriteInput,
    file_edit_input: FileEditInput,
    file_written: FileWritten,
    file_info_input: FileInfoInput,
    directory_input: DirectoryInput,
    file_move_input: FileMoveInput,
    file_delete_input: FileDeleteInput,
    file_deleted: FileDeleted,
    file_info: FileInfo,
    file_search_input: FileSearchInput,
    search_page: SearchPage,
    search_start_input: SearchStartInput,
    search_read_input: SearchReadInput,
    search_stop_input: SearchStopInput,
    search_list_input: SearchListInput,
    search_results: SearchResults,
    search_list: SearchList,
    config_get_input: ConfigGetInput,
    config_set_input: ConfigSetInput,
    config_view: ConfigView,
    process_list_input: ProcessListInput,
    process_page: ProcessPage,
    process_kill_input: ProcessKillInput,
    process_killed: ProcessKilled,
    url_read_input: UrlReadInput,
    url_content: UrlContent,
    capabilities_input: CapabilitiesInput,
    broker_capabilities: BrokerCapabilities,
    pdf_read_input: PdfReadInput,
    pdf_content: PdfContent,
    pdf_write_input: PdfWriteInput,
    pdf_edit_input: PdfEditInput,
    xlsx_read_input: XlsxReadInput,
    xlsx_content: XlsxContent,
    xlsx_write_input: XlsxWriteInput,
    xlsx_edit_input: XlsxEditInput,
    docx_read_input: DocxReadInput,
    docx_content: DocxContent,
    docx_write_input: DocxWriteInput,
    docx_edit_input: DocxEditInput,
    chunk_read_input: ChunkReadInput,
    chunk: Chunk,
    chunk_write_input: ChunkWriteInput,
    chunk_written: ChunkWritten,
    document_shown: DocumentShown,
    document_written: DocumentWritten,
    document_refusal: DocumentRefusal,
    bridge_error: BridgeError,
}

/// Sort every JSON object so output stays deterministic even if another crate
/// enables serde_json's preserve_order feature. Array order remains meaningful.
fn canonical_json(value: Value) -> Value {
    match value {
        Value::Object(object) => {
            let mut entries: Vec<_> = object.into_iter().collect();
            entries.sort_by(|left, right| left.0.cmp(&right.0));
            Value::Object(
                entries
                    .into_iter()
                    .map(|(key, value)| (key, canonical_json(value)))
                    .collect(),
            )
        }
        Value::Array(values) => Value::Array(values.into_iter().map(canonical_json).collect()),
        scalar => scalar,
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut arguments = std::env::args_os().skip(1);
    let output = match arguments.next() {
        None => None,
        Some(flag) if flag == "--output" => {
            let path = arguments.next().ok_or("--output requires a file path")?;
            if arguments.next().is_some() {
                return Err("Unexpected argument after output path".into());
            }
            Some(PathBuf::from(path))
        }
        Some(flag) if flag == "--help" || flag == "-h" => {
            println!(
                "Usage: export-contracts [--output FILE]\nExports canonical JSON Schema to stdout unless an output file is explicitly requested."
            );
            return Ok(());
        }
        Some(_) => return Err("Usage: export-contracts [--output FILE]".into()),
    };
    // A single generator/root allows Schemars to deduplicate all shared $defs.
    // The schema describes Serde's DTO deserialization contract, including
    // optional/defaulted request fields; broker domain bounds remain runtime checks.
    let schema = SchemaSettings::draft2020_12()
        .into_generator()
        .into_root_schema_for::<BrokerContracts>();
    let value = canonical_json(serde_json::to_value(schema)?);
    let mut bytes = serde_json::to_vec_pretty(&value)?;
    bytes.push(b'\n');
    match output {
        None => std::io::stdout().lock().write_all(&bytes)?,
        Some(path) => {
            if let Some(parent) = path
                .parent()
                .filter(|parent| !parent.as_os_str().is_empty())
            {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(path, bytes)?;
        }
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("Contract export failed: {error}");
        std::process::exit(1);
    }
}
