/**
 * Generated from canonical Rust DTOs in src/contracts.rs. DO NOT EDIT.
 * Generator: node deploy/scripts/generate-contracts.cjs
 * Drift check: node deploy/scripts/generate-contracts.cjs --check
 * JSON Schema: platform/contracts/schemas/broker-contracts.schema.json
 * Broker validation enforces domain bounds beyond these structural types.
 */

/**
 * The documents `read_file` reads itself, by the path's extension.
 */
export type DocumentFormat = "pdf" | "xlsx" | "docx";
/**
 * What a part was shown as.
 */
export type ShownAs = ("text" | "image") | "rows" | "outline";
/**
 * What a block is.
 */
export type DocxBlockKind = ("paragraph" | "table") | "heading" | "list_item" | "other";
/**
 * How an interactive operation takes input.
 */
export type InputMode = "terminal" | "pipe";
export type OperationState =
  | "accepted"
  | "running"
  | "succeeded"
  | "failed"
  | "cancelled"
  | "timed_out"
  | "interrupted"
  | "unknown";
export type ListScope = "mine" | "account";
/**
 * One change to a PDF's pages. Pages are counted from 1.
 */
export type PdfOperation =
  | {
      op: "delete";
      /**
       * The pages to remove, counted from 1.
       */
      pages: number[];
    }
  | {
      /**
       * The page the new pages go before, counted from 1.
       */
      at: number;
      /**
       * Markdown to make the new pages from. Give this or `source_path`, not both.
       */
      markdown?: string | null;
      op: "insert";
      /**
       * A PDF whose pages are inserted (absolute, `~/...`, or relative to the workspace).
       */
      source_path?: string | null;
    }
  | {
      /**
       * Degrees clockwise: 90, 180 or 270 (-90 is 270).
       */
      degrees: number;
      op: "rotate";
      /**
       * The pages to turn, counted from 1.
       */
      pages: number[];
    }
  | {
      op: "merge";
      /**
       * The PDF whose pages are added (absolute, `~/...`, or relative to the workspace).
       */
      source_path: string;
    };
export type SearchTarget = "names" | "contents";
/**
 * A named key: on a terminal, the bytes a terminal sends; on a pipe `enter` is a newline, `ctrl_c`
 * and `ctrl_backslash` signal the program (Linux only) and `ctrl_d` closes its input.
 */
export type Key =
  | "enter"
  | "tab"
  | "backspace"
  | "escape"
  | "up"
  | "down"
  | "left"
  | "right"
  | "home"
  | "end"
  | "page_up"
  | "page_down"
  | "delete"
  | "space"
  | "ctrl_c"
  | "ctrl_d"
  | "ctrl_z"
  | "ctrl_l"
  | "ctrl_u"
  | "ctrl_backslash";
/**
 * One cell a write or an edit puts: a number, a boolean, text, or null for none. Text that
 * starts with `=` is a formula unless `literal_strings`.
 */
export type XlsxCell = boolean | number | string;

/**
 * Export-only schema root. These fields reference canonical Rust DTOs and are
 * not a broker request or a second set of independently authored contracts.
 */
export interface BrokerContracts {
  bridge_error: BridgeError;
  broker_capabilities: BrokerCapabilities;
  capabilities_input: CapabilitiesInput;
  changes_input: ChangesInput;
  chunk: Chunk;
  chunk_read_input: ChunkReadInput;
  chunk_write_input: ChunkWriteInput;
  chunk_written: ChunkWritten;
  config_get_input: ConfigGetInput;
  config_set_input: ConfigSetInput;
  config_view: ConfigView;
  directory_input: DirectoryInput;
  document_refusal: DocumentRefusal;
  document_shown: DocumentShown;
  document_written: DocumentWritten;
  docx_content: DocxContent;
  docx_edit_input: DocxEditInput;
  docx_read_input: DocxReadInput;
  docx_write_input: DocxWriteInput;
  file_content: FileContent;
  file_delete_input: FileDeleteInput;
  file_deleted: FileDeleted;
  file_edit_input: FileEditInput;
  file_info: FileInfo;
  file_info_input: FileInfoInput;
  file_list_input: FileListInput;
  file_listing: FileListing;
  file_move_input: FileMoveInput;
  file_read_input: FileReadInput;
  file_search_input: FileSearchInput;
  file_write_input: FileWriteInput;
  file_written: FileWritten;
  get_input: GetInput;
  heartbeat_output: HeartbeatOutput;
  input_sent: InputSent;
  list_input: ListInput;
  operation_view: OperationView;
  operations_page: OperationsPage;
  output_page: OutputPage;
  pdf_content: PdfContent;
  pdf_edit_input: PdfEditInput;
  pdf_read_input: PdfReadInput;
  pdf_write_input: PdfWriteInput;
  process_kill_input: ProcessKillInput;
  process_killed: ProcessKilled;
  process_list_input: ProcessListInput;
  process_page: ProcessPage;
  read_input: ReadInput;
  resize_input: ResizeInput;
  revision: Revision;
  search_list: SearchList;
  search_list_input: SearchListInput;
  search_page: SearchPage;
  search_read_input: SearchReadInput;
  search_results: SearchResults;
  search_start_input: SearchStartInput;
  search_stop_input: SearchStopInput;
  send_input: SendInput;
  start_input: StartInput;
  start_output: StartOutput;
  url_content: UrlContent;
  url_read_input: UrlReadInput;
  wait_input: WaitInput;
  xlsx_content: XlsxContent;
  xlsx_edit_input: XlsxEditInput;
  xlsx_read_input: XlsxReadInput;
  xlsx_write_input: XlsxWriteInput;
}
export interface BridgeError {
  code: string;
  message: string;
}
/**
 * What a live broker is and what it serves, read from its policy alone. Never a local path,
 * a grant, an environment value or a credential, and no permission to run anything.
 */
export interface BrokerCapabilities {
  /**
   * The wire API version the broker speaks.
   */
  api_version: number;
  arch: string;
  /**
   * `account`: anything this OS account can run. `granted`: only the operator's grants.
   */
  exec_policy: string;
  /**
   * `linux`, `macos` or `windows`, and the CPU architecture.
   */
  os: string;
  /**
   * Whether a `command` line runs on the machine's shell (an `account` broker only).
   */
  shell_commands: boolean;
  /**
   * The request methods this broker answers under its policy; one it always refuses (a
   * `granted` broker's processes, settings changes and web reads) is left out. Listed is
   * not granted: the broker still checks each request.
   */
  supported_requests: string[];
  /**
   * The broker's build.
   */
  version: string;
  /**
   * `account`: files and jobs anywhere the account reaches. `workspace`: only inside the
   * broker's workspace.
   */
  workspace_scope: string;
}
export interface CapabilitiesInput {}
/**
 * Wait until the broker's operations change as a list shows them: one admitted, retired,
 * or moved to another state (output alone is not a change here). For a view that
 * re-lists only when something changed, instead of on a timer.
 */
export interface ChangesInput {
  /**
   * The revision your list reflects (from the last answer). Absent: answer at once with
   * the current revision. A broker that restarted answers at once, too.
   */
  after_revision?: number | null;
  /**
   * Longest to wait, 1..=50000 milliseconds; at the limit the same revision comes back.
   */
  timeout_ms: number;
}
/**
 * A chunk of a file.
 */
export interface Chunk {
  /**
   * The bytes, base64.
   */
  bytes_base64: string;
  /**
   * Whether this chunk reached the end of the file.
   */
  eof: boolean;
  /**
   * Which file object was read (as `FileContent::identity`): the same on every chunk of one
   * file.
   */
  identity?: string | null;
  offset: number;
  /**
   * The file's canonical path.
   */
  path: string;
  /**
   * The file's size when this chunk was read.
   */
  size: number;
}
/**
 * `file_chunk_read`: up to `max_bytes` of a file, from `offset`.
 */
export interface ChunkReadInput {
  /**
   * The `identity` the first chunk answered: a file replaced since is refused
   * (`changed_since_read`), so every chunk is of one file.
   */
  identity?: string | null;
  /**
   * Bytes to read, 1..=524288 ([`MAX_CHUNK_BYTES`]).
   */
  max_bytes: number;
  /**
   * The byte to start at.
   */
  offset?: number;
  /**
   * Path (absolute, `~/...`, or relative to the workspace) of the file.
   */
  path: string;
}
/**
 * `file_chunk_write`: bytes at `offset` of a file being written as `transfer`.
 */
export interface ChunkWriteInput {
  /**
   * The bytes, base64, at most [`MAX_CHUNK_BYTES`] of them.
   */
  bytes_base64: string;
  /**
   * Create missing parent directories.
   */
  create_dirs?: boolean;
  /**
   * The SHA-256 of the file already at `path`, which only then is replaced; left out, a
   * file there is refused (`already_exists`). Checked on the first chunk and the last.
   */
  expected_sha256?: string | null;
  /**
   * Where these bytes go: 0 starts the transfer; each next chunk starts where the last ended.
   */
  offset: number;
  /**
   * Path (absolute, `~/...`, or relative to the workspace) of the file to write.
   */
  path: string;
  /**
   * The whole file's SHA-256, on the last chunk: the part file is checked against it and,
   * when it matches, moved into place.
   */
  sha256?: string | null;
  /**
   * The transfer's id, `[a-z0-9-]` 8 to 64 long: it names the part file beside the target.
   */
  transfer: string;
}
/**
 * What a chunk written did.
 */
export interface ChunkWritten {
  /**
   * The file moved into place, after the last chunk.
   */
  done?: FileWritten | null;
  /**
   * The bytes the part file holds now: the next chunk's `offset`.
   */
  received: number;
}
export interface FileWritten {
  /**
   * Whether the file was created.
   */
  created: boolean;
  /**
   * The file's canonical path.
   */
  path: string;
  /**
   * For an edit: how many occurrences were replaced.
   */
  replacements?: number | null;
  /**
   * SHA-256 of its whole content after the change: pass it as `expected_sha256` next time.
   */
  sha256: string;
  /**
   * Its size after the change.
   */
  size: number;
}
export interface ConfigGetInput {}
export interface ConfigSetInput {
  /**
   * A key the description names (camelCase is read as snake_case); `telemetry_enabled`
   * takes only 0.
   */
  key: string;
  /**
   * A whole number, or a shell name for default_shell.
   */
  value: number | string;
}
export interface ConfigView {
  /**
   * The OS account the broker runs as, and its home directory (what `~` means).
   */
  account?: string | null;
  /**
   * The programs a `granted` broker runs (canonical paths).
   */
  allowed_executables: string[];
  arch: string;
  /**
   * The settings `set_config_value` changes.
   */
  changeable: string[];
  /**
   * What the last change did, for `set_config_value`.
   */
  changed?: string | null;
  /**
   * The broker.json this broker was started from, when it was started from one.
   */
  config_file?: string | null;
  /**
   * The shell a `command` with no `shell` runs in now: `default_shell` when it is set, else
   * this OS's default (on Windows that is powershell, with a .sh script or bash line in Git
   * Bash). Empty from a broker older than shell choice.
   */
  default_shell?: string;
  /**
   * `account`: anything this OS account can run. `granted`: only `allowed_executables`.
   */
  exec_policy: string;
  home?: string | null;
  /**
   * Jobs running at once.
   */
  max_concurrent: number;
  /**
   * Jobs kept, running and finished; the oldest finished one is retired past this.
   */
  max_operations: number;
  /**
   * Jobs held now, and how many of them are running.
   */
  operations_held: number;
  operations_running: number;
  /**
   * `linux`, `macos` or `windows`, and the CPU architecture.
   */
  os: string;
  /**
   * Output kept per job, in bytes.
   */
  output_limit_bytes: number;
  /**
   * The shells a `command` can run in on this machine, by the name `shell` takes, in the
   * broker's order. Empty from a broker older than shell choice.
   */
  shells?: string[];
  /**
   * The broker's build.
   */
  version: string;
  /**
   * Where a relative path and a job without `cwd` start (canonical).
   */
  workspace: string;
}
export interface DirectoryInput {
  /**
   * Path (absolute, `~/...`, or relative to the workspace) of the directory to make; missing parents are made too. An existing
   * directory is not an error.
   */
  path: string;
}
/**
 * A document tool's refusal: the broker's code and message, and what to do next. The broker
 * answers `{code, message}`; both tool surfaces take `next` from here ([`Self::of`]), as
 * they take a settings refusal's from `ConfigRefusal::of` (pattern D7).
 */
export interface DocumentRefusal {
  code: string;
  message: string;
  /**
   * What to do instead.
   */
  next?: string | null;
}
/**
 * What `read_file` showed of a document.
 */
export interface DocumentShown {
  format: DocumentFormat;
  /**
   * Pass as `offset` to read on; absent once the last was read.
   */
  next_offset?: number | null;
  /**
   * What the answer left out or changed, and why (a header repeated on every page).
   */
  notes?: string[];
  /**
   * What was shown, in order: a part per PDF page, one for a workbook's rows or a Word
   * document's outline or text.
   */
  parts: ShownPart[];
  /**
   * The document's canonical path.
   */
  path: string;
  /**
   * A workbook: the cells shown (`A1:C10`).
   */
  range?: string | null;
  /**
   * SHA-256 of the whole file: the guard for edit_pdf, edit_xlsx or edit_docx.
   */
  sha256: string;
  /**
   * A workbook: the sheet read.
   */
  sheet?: string | null;
  /**
   * A workbook: every sheet, with the rows and columns it uses.
   */
  sheets?: XlsxSheet[];
  /**
   * The estimated tokens of every part together.
   */
  tokens: number;
  /**
   * Pages (PDF), rows the sheet uses (Excel), or blocks (outline) or lines (text) of the
   * body (Word), in the whole document.
   */
  total: number;
}
/**
 * One part of a document as shown.
 */
export interface ShownPart {
  as: ShownAs;
  image?: ShownImage | null;
  /**
   * The PDF page, counted from 1.
   */
  page?: number | null;
  text?: string | null;
  /**
   * Its estimated tokens: text ⌈chars/4⌉, an image ⌈w/28⌉ × ⌈h/28⌉.
   */
  tokens: number;
  /**
   * The text was cut at the answer's size bound.
   */
  truncated?: boolean;
  /**
   * Why `auto` showed this page as an image.
   */
  why?: string | null;
}
/**
 * A page image. The tool surfaces hand `data` to the model as image content, not as text.
 */
export interface ShownImage {
  /**
   * The image, base64; empty once a surface has moved it into its own content.
   */
  data?: string;
  height: number;
  /**
   * `image/png` or `image/jpeg`.
   */
  mime_type: string;
  width: number;
}
/**
 * One sheet of a workbook, and the rows and columns it uses.
 */
export interface XlsxSheet {
  cols: number;
  name: string;
  rows: number;
}
/**
 * What `write_pdf` and `edit_pdf` wrote (and every document write and edit, pattern D6).
 */
export interface DocumentWritten {
  /**
   * Cells the write or edit put (Excel).
   */
  cells?: number | null;
  /**
   * Whether the file was created.
   */
  created: boolean;
  /**
   * Pages in the document written (PDF and Word).
   */
  pages?: number | null;
  /**
   * The part the edit changed (Word: `document`, `header1`, ...).
   */
  part?: string | null;
  /**
   * The file's canonical path.
   */
  path: string;
  /**
   * How many times the edit replaced its text (Word).
   */
  replacements?: number | null;
  /**
   * SHA-256 of the whole file: pass it as `expected_sha256` next time.
   */
  sha256: string;
  /**
   * Sheets in the workbook written (Excel).
   */
  sheets?: number | null;
  /**
   * Its size in bytes.
   */
  size: number;
}
/**
 * What `read_docx` read.
 */
export interface DocxContent {
  /**
   * The first block (of those the outline lists) or line read, counted from 0.
   */
  from: number;
  /**
   * With `text` or `xml`, the lines read, each ending in a line break.
   */
  lines?: string | null;
  /**
   * What this answer shows.
   */
  mode: "outline" | "text" | "xml";
  /**
   * Pass as `offset` to read on; absent once the last was read.
   */
  next_offset?: number | null;
  /**
   * With `outline`, the blocks read, in order. An empty paragraph is left out, and the
   * index still counts it: index is the block's place among the part's blocks.
   */
  outline?: DocxBlock[];
  /**
   * The part read (`document`, `header1`, ...).
   */
  part: string;
  /**
   * Every part read_docx shows and edit_docx changes: `document`, then each header and
   * footer.
   */
  parts: string[];
  /**
   * The document's canonical path.
   */
  path: string;
  /**
   * SHA-256 of the whole file: pass it as `expected_sha256` to edit_docx.
   */
  sha256: string;
  /**
   * Blocks the outline lists (empty paragraphs left out), or lines (text, xml), in the
   * whole part.
   */
  total: number;
  /**
   * The answer stopped at its size bound inside a block or line: it is cut, and
   * `next_offset` goes past it.
   */
  truncated?: boolean;
}
/**
 * One block of a part, as the outline shows it.
 */
export interface DocxBlock {
  /**
   * Images it shows.
   */
  images?: number;
  /**
   * Its place among the part's blocks, counted from 0 (empty paragraphs count).
   */
  index: number;
  kind: DocxBlockKind;
  /**
   * The paragraph or table style it names (`Heading1`, `ListParagraph`).
   */
  style?: string | null;
  /**
   * Its text: what the document shows, without field codes or tracked deletions. A table
   * is a row a line, `| a | b |`.
   */
  text: string;
}
/**
 * `edit_docx`: exact XML replaced in one part of an existing document, in place or into
 * `output_path`. Only that part changes; every other part (styles, numbering, images,
 * the other headers and footers) is kept byte for byte, and so is every byte of the part
 * outside the text replaced.
 */
export interface DocxEditInput {
  /**
   * Milliseconds the edit may take, 1000..=120000 (default 60000).
   */
  deadline_ms?: number;
  /**
   * How many times `old_xml` must occur in the part (default 1); any other count changes
   * nothing.
   */
  expected_replacements?: number;
  /**
   * The SHA-256 `path` was read at (read_docx's `sha256`): a file changed since is not
   * edited.
   */
  expected_sha256?: string | null;
  /**
   * What replaces it, in the same form (a line break and the indentation after it are dropped,
   * so the view's lines may be copied). The part must stay well-formed XML.
   */
  new_xml: string;
  /**
   * The XML to replace, as read_docx shows it with `mode: xml`: whole lines, or text within one.
   */
  old_xml: string;
  /**
   * Write the result here instead of replacing `path`.
   */
  output_path?: string | null;
  /**
   * Replace a file already at `output_path`; without it an existing one is refused.
   */
  overwrite?: boolean;
  /**
   * The part to change: `document` (the body, the default), or a header or footer by the
   * name read_docx's `parts` lists.
   */
  part?: string;
  /**
   * The document to change (absolute, `~/...`, or relative to the workspace).
   */
  path: string;
}
/**
 * `read_docx`: one part of a document, a window at a time.
 */
export interface DocxReadInput {
  /**
   * Milliseconds the read may take, 1000..=120000 (default 60000).
   */
  deadline_ms?: number;
  /**
   * How many blocks or lines to read, 1..=1000 (default 200). `next_offset` says where to
   * go on.
   */
  length?: number;
  /**
   * `outline` (default: each block with its index, kind, style and text), `text` (plain text,
   * headings with `#`, list items with `-`, table rows as `| a | b |`) or `xml` (what
   * edit_docx's old_xml matches).
   */
  mode?: "outline" | "text" | "xml";
  /**
   * The first block the outline lists (not its index) or line (text, xml) to read, counted
   * from 0; negative counts from the end (-1 is the last). Default 0.
   */
  offset?: number;
  /**
   * The part to read: `document` (the body, the default), or a header or footer by the
   * name `parts` lists (`header1`, `footer2`).
   */
  part?: string;
  /**
   * The document (absolute, `~/...`, or relative to the workspace).
   */
  path: string;
}
/**
 * `write_docx`: a new Word document from markdown, given inline or as a file.
 */
export interface DocxWriteInput {
  /**
   * The document's author, in its properties.
   */
  author?: string | null;
  /**
   * Milliseconds the write may take, 1000..=120000 (default 60000).
   */
  deadline_ms?: number;
  /**
   * The SHA-256 the existing file was read at: a file changed since is not replaced.
   */
  expected_sha256?: string | null;
  /**
   * The content as markdown: headings, emphasis, lists, tables, code, quotes, links,
   * images (`![alt](path)`, PNG, JPEG or GIF from the machine's files) and page breaks
   * (`<!-- pagebreak -->`). This or `source_path`, not both.
   */
  markdown?: string | null;
  /**
   * Replace a file already at `path`; without it an existing file is refused.
   */
  overwrite?: boolean;
  /**
   * The document to write (absolute, `~/...`, or relative to the workspace).
   */
  path: string;
  /**
   * A markdown file to make the document from, for content larger than one call carries;
   * an image path in it is relative to that file's directory.
   */
  source_path?: string | null;
  /**
   * The document's title, in its properties.
   */
  title?: string | null;
}
export interface FileContent {
  /**
   * The raw bytes, base64, when they are not text.
   */
  bytes_base64?: string | null;
  /**
   * Whether this page reached the end of the file.
   */
  eof: boolean;
  /**
   * Which file object was read: device and inode on Unix, volume serial and file ID on
   * Windows. It stays through a rename and changes when the file is replaced by another, so
   * pages read in turn are known to be of one file when it is the same on each.
   */
  identity?: string | null;
  modified_ms?: number | null;
  /**
   * Read by lines: the `start_line` to read on from, when lines remain and the number
   * is known. A single line longer than `max_bytes` is read on by bytes, from
   * `next_offset`.
   */
  next_line?: number | null;
  /**
   * The offset to read on from.
   */
  next_offset: number;
  /**
   * Where these bytes start.
   */
  offset: number;
  /**
   * The file's canonical path.
   */
  path: string;
  /**
   * SHA-256 of the whole file, only when this read returned every byte. A page
   * checksum is never a write guard; request get_file_info with sha256 for larger files.
   */
  sha256?: string | null;
  /**
   * The file's size in bytes when it was read.
   */
  size: number;
  /**
   * Read by lines: the 1-based number of the first line returned, when known (always
   * for a positive `start_line`; from the end, for files up to 8 MiB).
   */
  start_line?: number | null;
  /**
   * The bytes as text, when they are UTF-8 text. A character split at the end of the
   * page is left for the next read.
   */
  text?: string | null;
  /**
   * Read by lines: the file's line count, for files up to 8 MiB, or once a read from a
   * known line number reaches the end.
   */
  total_lines?: number | null;
}
/**
 * Delete one regular file only after checking its whole-file content. Never recursive.
 */
export interface FileDeleteInput {
  /**
   * SHA-256 from get_file_info with sha256=true, or a complete read/write result.
   */
  expected_sha256: string;
  /**
   * Path (absolute, home-relative or workspace-relative) of the regular file to remove.
   */
  path: string;
}
export interface FileDeleted {
  path: string;
  /**
   * Verified whole-file digest of the removed regular file.
   */
  sha256: string;
}
export interface FileEditInput {
  /**
   * How many times `old_text` must occur (default 1); every occurrence is replaced, and
   * a different count changes nothing.
   */
  expected_replacements?: number;
  /**
   * Text to put in its place.
   */
  new_text: string;
  /**
   * Exact text to find, including whitespace and line endings.
   */
  old_text: string;
  /**
   * Path (absolute, `~/...`, or relative to the workspace) of a UTF-8 text file.
   */
  path: string;
}
export interface FileInfo {
  created_ms?: number | null;
  /**
   * A .pdf, .xlsx or .docx: its pages, sheets, or paragraphs and tables.
   */
  document?: DocumentFacts | null;
  /**
   * `file`, `dir`, `symlink` or `other`.
   */
  kind: string;
  /**
   * For a text file of at most 8 MiB: how many lines it has.
   */
  lines?: number | null;
  /**
   * Where a symbolic link points, as stored in the link.
   */
  link_target?: string | null;
  /**
   * After create_directory: whether this call made it (false: it existed already).
   */
  made?: boolean | null;
  /**
   * Unix permission bits in octal (`0644`); absent on Windows.
   */
  mode?: string | null;
  modified_ms?: number | null;
  /**
   * The path, canonical up to its own name (a link is reported as itself).
   */
  path: string;
  /**
   * Whether its permissions mark it read-only.
   */
  readonly: boolean;
  /**
   * After move_file: whether a file at the destination was replaced.
   */
  replaced?: boolean | null;
  /**
   * Whole-file SHA-256, when explicitly requested for a regular file.
   */
  sha256?: string | null;
  /**
   * Size in bytes (for a link, the link's own).
   */
  size: number;
}
/**
 * What a document holds, as `get_file_info` adds it.
 */
export interface DocumentFacts {
  /**
   * A PDF's pages.
   */
  pages?: number | null;
  /**
   * A Word document's paragraphs in its body (headings and list items count).
   */
  paragraphs?: number | null;
  /**
   * A workbook's sheets, with the rows and columns each uses.
   */
  sheets?: XlsxSheet[];
  /**
   * A Word document's tables in its body.
   */
  tables?: number | null;
  /**
   * Why the document could not be read for these (`code: message`); the rest of the
   * file's information stands.
   */
  unreadable?: string | null;
}
export interface FileInfoInput {
  /**
   * Path (absolute, `~/...`, or relative to the workspace) of a file, directory or symbolic link.
   */
  path: string;
  /**
   * Stream a whole-file SHA-256 for a guarded change. Refuses non-regular files,
   * a changing file or a checksum that cannot finish within the broker deadline.
   */
  sha256?: boolean;
}
export interface FileListInput {
  /**
   * Where to go on from: the previous page's `next_cursor`. Absent for the first page.
   */
  cursor?: string | null;
  /**
   * How many levels below it to include, 0..=3 (default 0: its own entries).
   */
  depth?: number;
  /**
   * `concise` (default) leaves out modified times; `full` keeps them.
   */
  detail?: "concise" | "full";
  /**
   * Most entries to return, 1..=1000 (default 200).
   */
  max_entries?: number;
  /**
   * Path (absolute, `~/...`, or relative to the workspace) of the directory.
   */
  path: string;
}
export interface FileListing {
  /**
   * Directories first at each level, then by name.
   */
  entries: FileEntry[];
  /**
   * When it did: how to go on, or narrow the listing.
   */
  next?: string | null;
  /**
   * When it did: pass this as `cursor` for the entries after these, in the same order.
   */
  next_cursor?: string | null;
  /**
   * The directory's canonical path.
   */
  path: string;
  /**
   * Whether `max_entries` cut the listing short.
   */
  truncated: boolean;
}
export interface FileEntry {
  /**
   * Why a directory's own entries are missing (it could not be read).
   */
  error?: string | null;
  /**
   * `file`, `dir`, `symlink` or `other`. Symbolic links are listed, never followed.
   */
  kind: string;
  modified_ms?: number | null;
  /**
   * True when the name on disk is not valid Unicode: `path` shows it with U+FFFD in
   * place of what could not be decoded, so it cannot be used to reach the entry.
   */
  name_lossy?: boolean;
  /**
   * Path relative to the listed directory, `/`-separated.
   */
  path: string;
  size?: number | null;
}
export interface FileMoveInput {
  /**
   * Path (absolute, `~/...`, or relative to the workspace) it moves to, on the same filesystem. Its parent directory must exist.
   */
  destination: string;
  /**
   * Move only if the source file still has this whole-file SHA-256. Required on a hub with
   * accounts.
   */
  expected_sha256?: string | null;
  /**
   * Replace a file already at the destination (never a directory). Default false: an
   * existing destination refuses the move and changes nothing.
   */
  overwrite?: boolean;
  /**
   * Path (absolute, `~/...`, or relative to the workspace) of the file, directory or link to move or rename (a link moves as
   * itself, never what it points to).
   */
  source: string;
}
export interface FileReadInput {
  /**
   * A .pdf, .xlsx or .docx: `auto` (default; a page's text when it has usable text, else
   * its image), `text`, or `images` (every PDF page drawn).
   */
  as?: "auto" | "text" | "images";
  /**
   * With `start_line`: lines to read, 1..=5000 (default 1000), within `max_bytes`. A document:
   * pages (1..=50, default 10), rows (1..=1000, default 100) or blocks.
   */
  line_count?: number | null;
  /**
   * Bytes to read, 1..=24576 (default 8192). Read on from `next_offset` for more.
   */
  max_bytes?: number;
  /**
   * Byte offset to start at; negative counts back from the end. With `start_line`: the
   * `next_offset` that came with it. A document: the first page, row or block, from 0.
   */
  offset?: number;
  /**
   * Path (absolute, `~/...`, or relative to the workspace) of the file.
   */
  path: string;
  /**
   * A workbook: the sheet or cells (`Sheet!A1:C10`, or a sheet's name; default the first
   * sheet).
   */
  range?: string | null;
  /**
   * Read by lines instead of bytes: the 1-based line to start at, or negative to count
   * back from the end (-50: the last 50 lines). `offset` is then not used.
   */
  start_line?: number | null;
}
export interface FileSearchInput {
  /**
   * Match case exactly; by default case is ignored.
   */
  case_sensitive?: boolean;
  /**
   * Lines of context before and after each content match, 0..=5.
   */
  context_lines?: number;
  /**
   * Where to go on from: the previous page's `next_cursor`. Absent for the first page.
   */
  cursor?: string | null;
  /**
   * `concise` (default) names a file once for its run of content matches; `full` on each.
   */
  detail?: "concise" | "full";
  /**
   * Only files whose name matches this glob, such as `*.rs` or `*.{ts,tsx}`.
   */
  glob?: string | null;
  /**
   * Also search hidden files and what .gitignore excludes (both are skipped by default,
   * as git and ripgrep skip them).
   */
  include_ignored?: boolean;
  /**
   * Most matches on this page, 1..=500 (default 100).
   */
  max_results?: number;
  /**
   * Directory to search (absolute, `~/...`, or relative to the workspace).
   */
  path: string;
  /**
   * What to look for: plain text, or a regular expression with `regex`.
   */
  pattern: string;
  /**
   * Read `pattern` as a regular expression (Rust syntax, like ripgrep's).
   */
  regex?: boolean;
  /**
   * `names` (default) or `contents`.
   */
  target?: "names" | "contents";
}
export interface FileWriteInput {
  /**
   * The content as base64 bytes. At most 32 KiB of content per call; append for more.
   */
  bytes_base64?: string | null;
  /**
   * Create missing parent directories.
   */
  create_dirs?: boolean;
  /**
   * Overwrite only if the file's current SHA-256 is this (from an earlier write or
   * edit), so a change made in between is not lost.
   */
  expected_sha256?: string | null;
  /**
   * overwrite (default), create (refuse if it exists) or append.
   */
  mode?: "overwrite" | "create" | "append";
  /**
   * Path (absolute, `~/...`, or relative to the workspace) of the file.
   */
  path: string;
  /**
   * The content as text, written as UTF-8 exactly as given. Give this or `bytes_base64`.
   */
  text?: string | null;
}
export interface GetInput {
  /**
   * The operation ID returned by operation_start or run.
   */
  operation_id: string;
}
/**
 * Receipt for an explicitly renewed, already admitted hosted process.
 */
export interface HeartbeatOutput {
  /**
   * Acknowledged authority deadline, in Unix milliseconds. Does not extend the
   * program's own execution deadline or its task lease.
   */
  expires_at_ms: number;
  operation_id: string;
}
/**
 * Input delivered to the program.
 */
export interface InputSent {
  /**
   * The output sequence just before this input: what it caused is after it, so read or
   * wait from here (`operation_read` cursor, `operation_wait` output_after).
   */
  cursor: number;
  operation: OperationView;
}
export interface OperationView {
  args: string[];
  cancellation_requested: boolean;
  created_at_ms: number;
  cwd: string;
  deadline_ms: number;
  detail?: string | null;
  executable: string;
  exit_code?: number | null;
  /**
   * Present for an interactive operation: how it takes input and whether it still can.
   */
  interactive?: InteractiveView | null;
  operation_id: string;
  output_complete: boolean;
  /**
   * Root process and its inherited process group only; this is not OS containment.
   */
  ownership_scope: string;
  state: OperationState;
  updated_at_ms: number;
}
/**
 * An interactive operation's input, as it stands.
 */
export interface InteractiveView {
  /**
   * Present while the program waits at a prompt: its output ends in one the broker knows (a
   * REPL's `>>> `, a shell's `$ `, PowerShell's `PS C:\> `, a `[y/N]` or `password:`
   * question) and nothing more came for a moment. The prompt's line, cut when long. Type
   * the answer with operation_input.
   */
  awaiting_input?: string | null;
  /**
   * The terminal's current size (terminal mode).
   */
  cols: number;
  /**
   * Whether `operation_input` can still reach the program.
   */
  input_open: boolean;
  /**
   * Links the program's output asks a person to open (a sign-in page), oldest first, each
   * with the code the page asks for when the output says one. Read from the output each
   * time, never kept. Hand one to the person with `operation_hand_off`.
   */
  links?: OfferedLink[];
  mode: InputMode;
  rows: number;
  /**
   * Until when (milliseconds since the Unix epoch) one client holds the keyboard; others
   * wait or take it over. Absent when nobody holds it.
   */
  writer_until_ms?: number | null;
}
/**
 * A link an interactive program's output asks a person to open.
 */
export interface OfferedLink {
  /**
   * The code the output says to enter there (`ABCD-1234`), when it says one.
   */
  code?: string | null;
  /**
   * The address is on the machine itself (`localhost`, `127.0.0.1`): a phone cannot open it,
   * so the program needs another way to sign in (`--device`, `--no-browser`).
   */
  local?: boolean;
  /**
   * The address, as printed (`https://github.com/login/device`).
   */
  url: string;
}
export interface ListInput {
  /**
   * Most operations to return, 1..=64 (default 32).
   */
  limit?: number;
  /**
   * Number of operations to skip (default 0).
   */
  offset?: number;
  /**
   * `account` (default): what any conversation of this account started, also before a restart;
   * `mine`: only what this conversation started.
   */
  scope?: ListScope | null;
}
export interface OperationsPage {
  next_offset?: number | null;
  operations: OperationSummary[];
}
export interface OperationSummary {
  /**
   * Present while an interactive operation waits at a prompt: the prompt (see
   * `InteractiveView::awaiting_input`).
   */
  awaiting_input?: string | null;
  created_at_ms: number;
  /**
   * Bounded display preview only. Execute only the exact argv from the canonical request.
   */
  display_command: string;
  /**
   * How an interactive operation takes input; absent for one that takes none.
   */
  interactive?: InputMode | null;
  operation_id: string;
  state: OperationState;
  updated_at_ms: number;
}
export interface OutputPage {
  earliest_retained_sequence: number;
  frames: OutputFrame[];
  /**
   * True when requested output was evicted from this operation's bounded retention.
   */
  gap: boolean;
  has_more: boolean;
  latest_sequence: number;
  next_cursor: number;
  operation: OperationView;
  operation_id: string;
}
export interface OutputFrame {
  /**
   * Raw process bytes, losslessly encoded. Text below is a UTF-8 convenience view. An
   * answer to an AI leaves it out when the text is the same bytes (`detail: concise`).
   */
  bytes_base64?: string;
  sequence: number;
  stream: string;
  /**
   * Incrementally decoded per stream; split UTF-8 sequences are retained between chunks.
   */
  text: string;
}
/**
 * What `read_pdf` read.
 */
export interface PdfContent {
  /**
   * The document's author, when it names one and `include_metadata` asked.
   */
  author?: string | null;
  /**
   * Whether the file is encrypted (one that opens without a password is still read).
   */
  encrypted: boolean;
  /**
   * The first page read, counted from 1 (0 when nothing was read).
   */
  from: number;
  /**
   * Pass as `offset` to read on; absent once the last page was read.
   */
  next_offset?: number | null;
  /**
   * The page drawn as a PNG, when `page_image` asked.
   */
  page_image?: PageImageWritten | null;
  /**
   * Each page read, in order, with its text.
   */
  pages: PdfPage[];
  /**
   * The PDF's canonical path.
   */
  path: string;
  /**
   * SHA-256 of the whole file: pass it as `expected_sha256` to edit_pdf.
   */
  sha256: string;
  /**
   * The document's title, when it names one and `include_metadata` asked.
   */
  title?: string | null;
  /**
   * The last page read, counted from 1 (0 when nothing was read).
   */
  to: number;
  /**
   * Pages in the whole document.
   */
  total_pages: number;
}
/**
 * The PNG `page_image` wrote.
 */
export interface PageImageWritten {
  height: number;
  /**
   * The page drawn, counted from 1.
   */
  page: number;
  /**
   * The PNG's canonical path: read it with read_image.
   */
  path: string;
  /**
   * Its size in bytes.
   */
  size: number;
  width: number;
}
/**
 * One page's text.
 */
export interface PdfPage {
  /**
   * The page, counted from 1.
   */
  page: number;
  /**
   * Its text, as the PDF orders it.
   */
  text: string;
  /**
   * The text was cut at the answer's size bound; the rest is not in this answer.
   */
  truncated?: boolean;
  /**
   * Why this page's text could not be read, when it could not; `text` is then empty.
   */
  unreadable?: string | null;
}
/**
 * `edit_pdf`: an existing PDF's pages changed, in place or into `output_path`.
 */
export interface PdfEditInput {
  /**
   * Milliseconds the edit may take, 1000..=120000 (default 60000).
   */
  deadline_ms?: number;
  /**
   * The SHA-256 `path` was read at (read_pdf's `sha256`): a file changed since is not
   * edited.
   */
  expected_sha256?: string | null;
  /**
   * What to do, 1..=16, in order: a later operation counts pages as the earlier ones left them.
   */
  operations: PdfOperation[];
  /**
   * Write the result here instead of replacing `path`.
   */
  output_path?: string | null;
  /**
   * Replace a file already at `output_path`; without it an existing one is refused.
   */
  overwrite?: boolean;
  /**
   * The PDF to change (absolute, `~/...`, or relative to the workspace).
   */
  path: string;
}
/**
 * `read_pdf`: text by page, the document's title and author, and optionally one page drawn
 * as a PNG file.
 */
export interface PdfReadInput {
  /**
   * Milliseconds the read may take, 1000..=120000 (default 60000).
   */
  deadline_ms?: number;
  /**
   * Also say the document's title and author (default true).
   */
  include_metadata?: boolean;
  /**
   * How many pages to read, 1..=50 (default 10). A page past the end is not an error:
   * `to` says where the reading stopped and `next_offset` where to go on.
   */
  length?: number;
  /**
   * The first page to read, counted from 0; negative counts from the end (-1 is the last
   * page). Default 0.
   */
  offset?: number;
  /**
   * Draw one page as a PNG file, to look at with read_image.
   */
  page_image?: PdfPageImage | null;
  /**
   * The PDF (absolute, `~/...`, or relative to the workspace).
   */
  path: string;
}
/**
 * One page drawn as a PNG, written to a new file.
 */
export interface PdfPageImage {
  /**
   * The PNG file to write (absolute, `~/...`, or relative to the workspace); it must not
   * exist yet.
   */
  into: string;
  /**
   * The page to draw, counted from 1.
   */
  page: number;
  /**
   * The image's width in pixels, 16..=4000 (default 1600); the height follows the page.
   */
  width?: number;
}
/**
 * `write_pdf`: a new PDF from markdown, given inline or as a file.
 */
export interface PdfWriteInput {
  /**
   * The document's author, in its metadata.
   */
  author?: string | null;
  /**
   * Milliseconds the render may take, 1000..=120000 (default 60000).
   */
  deadline_ms?: number;
  /**
   * The SHA-256 the existing file was read at: a file changed since is not replaced.
   */
  expected_sha256?: string | null;
  /**
   * The content as markdown, images (`![alt](path)`) from the machine's files. This or
   * `source_path`, not both.
   */
  markdown?: string | null;
  /**
   * Replace a file already at `path`; without it an existing file is refused.
   */
  overwrite?: boolean;
  /**
   * The PDF to write (absolute, `~/...`, or relative to the workspace).
   */
  path: string;
  /**
   * A markdown file to make the PDF from, for content larger than one call carries; an
   * image path in it is relative to that file's directory.
   */
  source_path?: string | null;
  /**
   * The document's title, in its metadata.
   */
  title?: string | null;
}
export interface ProcessKillInput {
  /**
   * Kill at once (SIGKILL) instead of asking it to stop (SIGTERM). On Windows a process is
   * always ended at once.
   */
  force?: boolean;
  /**
   * The process ID, from list_processes.
   */
  pid: number;
}
export interface ProcessKilled {
  /**
   * Whether it was gone within a few seconds.
   */
  exited: boolean;
  name: string;
  pid: number;
  /**
   * `terminate` or `kill`.
   */
  signal: string;
}
export interface ProcessListInput {
  /**
   * Only processes whose name or command line contains this (case ignored).
   */
  filter?: string | null;
  /**
   * Most processes to return, 1..=1000 (default 200), busiest first.
   */
  max_results?: number;
}
export interface ProcessPage {
  /**
   * Processes that matched, before `max_results`.
   */
  matched: number;
  processes: ProcessInfo[];
  /**
   * Processes on the machine.
   */
  total: number;
}
export interface ProcessInfo {
  /**
   * This broker, a process it runs under, or another Devagotchi process (its link, an
   * adapter): stopping it would cut this connection, so kill_process refuses it.
   */
  broker?: boolean;
  /**
   * The command line, cut when very long.
   */
  command: string;
  /**
   * Share of one CPU over a short sample (100 is one whole core).
   */
  cpu_percent: number;
  memory_bytes: number;
  name: string;
  /**
   * The Devagotchi job this process belongs to, when it is one of this broker's.
   */
  operation_id?: string | null;
  parent_pid?: number | null;
  pid: number;
  /**
   * When it started, ms since the epoch.
   */
  started_at_ms?: number | null;
  /**
   * The OS account it runs as.
   */
  user?: string | null;
}
export interface ReadInput {
  /**
   * Last sequence consumed, starting at zero. Reading never advances another reader.
   */
  cursor?: number;
  /**
   * Maximum raw bytes to return, 1024..=16384. Frames are at most 1024 bytes.
   */
  max_bytes?: number;
  /**
   * The operation ID returned by operation_start or run.
   */
  operation_id: string;
}
export interface ResizeInput {
  /**
   * New width, 2..=500 columns.
   */
  cols: number;
  /**
   * The operation ID returned by operation_start or run.
   */
  operation_id: string;
  /**
   * New height, 1..=200 rows.
   */
  rows: number;
  /**
   * As for `operation_input`.
   */
  take_over?: boolean;
}
/**
 * The broker's current operations revision.
 */
export interface Revision {
  revision: number;
}
export interface SearchList {
  /**
   * The caller's account's searches, newest first.
   */
  searches: SearchSummary[];
}
export interface SearchSummary {
  complete: boolean;
  found: number;
  path: string;
  pattern: string;
  read_at_ms: number;
  running: boolean;
  search_id: string;
  /**
   * When it started and when it was last started or read, ms since the epoch.
   */
  started_at_ms: number;
  stopped_by?: string | null;
  target: SearchTarget;
}
export interface SearchListInput {}
export interface SearchPage {
  /**
   * True when the whole search is done; false with `next_cursor` when there is more.
   */
  complete: boolean;
  /**
   * Files whose contents this page read (contents searches).
   */
  files_searched: number;
  /**
   * Files this page could not search: unreadable, binary, or over 8 MiB.
   */
  files_skipped: number;
  /**
   * In path order: a directory's entries by name, each directory's contents where its name
   * falls. Within a file, by line.
   */
  matches: SearchMatch[];
  /**
   * When there is more: how to go on, or narrow the search.
   */
  next?: string | null;
  /**
   * Pass as `cursor`, with the same other inputs, for the next page.
   */
  next_cursor?: string | null;
  /**
   * The searched directory's canonical path.
   */
  path: string;
  /**
   * Why this page stopped early: `max_results` or `time`.
   */
  stopped_by?: string | null;
}
export interface SearchMatch {
  /**
   * Lines just after the match, in order.
   */
  after?: string[];
  /**
   * Lines just before the match, in order.
   */
  before?: string[];
  /**
   * `file` or `dir`, for a name match.
   */
  kind?: string | null;
  /**
   * The matching line's number (1-based), for a content match.
   */
  line?: number | null;
  /**
   * Path relative to the searched directory, `/`-separated. Absent from a content match in
   * the same file as the match before it (`detail: concise`).
   */
  path?: string;
  /**
   * The matching line, without its line ending; a very long line is cut.
   */
  text?: string | null;
}
export interface SearchReadInput {
  /**
   * `concise` (default) names a file once for its run of content matches; `full` on each.
   */
  detail?: "concise" | "full";
  /**
   * The first match to return, counted from 0: the last answer's `next_offset` (default 0).
   */
  offset?: number;
  /**
   * Most matches this answer carries, 1..=500 (default 100).
   */
  page_size?: number;
  /**
   * The search ID returned by search_start.
   */
  search_id: string;
}
/**
 * One page of a search session's matches, and how the search stands.
 */
export interface SearchResults {
  /**
   * True when the whole tree was searched.
   */
  complete: boolean;
  /**
   * The search's own failure, when `stopped_by` is `error`: its code and message.
   */
  error?: string | null;
  /**
   * Files whose contents were read (contents searches), and files that could not be
   * searched (unreadable, binary, or over 8 MiB).
   */
  files_searched: number;
  files_skipped: number;
  /**
   * Matches found so far.
   */
  found: number;
  /**
   * In the order they were found, from `offset`.
   */
  matches: SearchMatch[];
  /**
   * When more matches were found than this answer holds: how many, and how to read them.
   */
  next?: string | null;
  /**
   * Pass as `offset` to search_read for the matches after these.
   */
  next_offset: number;
  /**
   * Where these matches start, counted from 0.
   */
  offset: number;
  /**
   * The searched directory's canonical path.
   */
  path: string;
  /**
   * Whether the search is still looking: read again later for more.
   */
  running: boolean;
  /**
   * Pass to search_read, search_stop.
   */
  search_id: string;
  /**
   * Why it ended before the whole tree: `max_results`, `stopped` (search_stop), `idle`
   * (nobody read it), or `error` (see `error`).
   */
  stopped_by?: string | null;
}
export interface SearchStartInput {
  /**
   * Match case exactly; by default case is ignored.
   */
  case_sensitive?: boolean;
  /**
   * Lines of context before and after each content match, 0..=5.
   */
  context_lines?: number;
  /**
   * `concise` (default) names a file once for its run of content matches; `full` on each.
   */
  detail?: "concise" | "full";
  /**
   * Only files whose name matches this glob, such as `*.rs` or `*.{ts,tsx}`.
   */
  glob?: string | null;
  /**
   * Also search hidden files and what .gitignore excludes (both are skipped by default,
   * as git and ripgrep skip them).
   */
  include_ignored?: boolean;
  /**
   * Most matches the search keeps before it stops, 1..=10000 (default 1000).
   */
  max_results?: number;
  /**
   * Most matches this answer carries, 1..=500 (default 100); read the rest with
   * search_read.
   */
  page_size?: number;
  /**
   * Directory to search (absolute, `~/...`, or relative to the workspace).
   */
  path: string;
  /**
   * What to look for: plain text, or a regular expression with `regex`.
   */
  pattern: string;
  /**
   * Read `pattern` as a regular expression (Rust syntax, like ripgrep's).
   */
  regex?: boolean;
  /**
   * `names` (default) or `contents`.
   */
  target?: "names" | "contents";
}
export interface SearchStopInput {
  /**
   * The search ID returned by search_start.
   */
  search_id: string;
}
export interface SendInput {
  /**
   * Keys pressed after the text, in order (at most 64).
   */
  keys?: Key[];
  /**
   * The operation ID returned by operation_start or run.
   */
  operation_id: string;
  /**
   * Drive an operation another conversation or client of the same account started, or
   * take the keyboard from the one holding it. Never reaches another account's.
   */
  take_over?: boolean;
  /**
   * Text to type, exactly as given (UTF-8, at most 16 KiB). Nothing is added: end a line
   * with the `enter` key.
   */
  text?: string | null;
}
export interface StartInput {
  /**
   * Exact argument vector. No shell parsing, interpolation, or added command text.
   */
  args?: string[];
  /**
   * One pipe for stdout and stderr, in the order written; every frame is then `stdout`. Ignored
   * for an interactive operation.
   */
  combined_output?: boolean;
  /**
   * A command line for the machine's shell (see `shell`), on a broker that runs commands as
   * its account. This or `executable`, not both.
   */
  command?: string | null;
  /**
   * Working directory (absolute, `~/...`, or relative to the workspace); defaults to the
   * workspace. A broker that runs only
   * granted programs keeps it within the workspace.
   */
  cwd?: string | null;
  /**
   * Execution deadline, not a client wait timeout. 1..=[`MAX_DEADLINE_MS`] milliseconds.
   */
  deadline_ms: number;
  /**
   * The program to run with `args`: a name on PATH or a path (absolute, or relative to `cwd`); a
   * script runs with its interpreter, never a file association. A broker that runs only granted
   * programs needs it granted. Empty when `command` is given.
   */
  executable?: string;
  /**
   * A caller-created retry key. The same key and inputs return the same operation.
   */
  idempotency_key: string;
  /**
   * Keep the program's input open for `operation_input`: a pseudo-terminal (`terminal`, the
   * default: prompts, REPLs, sign-ins) or a plain pipe (`pipe`). Absent: stdin is the null
   * device.
   */
  interactive?: InteractiveInput | null;
  /**
   * The shell for `command`, one of get_config's `shells`; absent, its `default_shell`.
   */
  shell?: string | null;
}
export interface InteractiveInput {
  /**
   * Terminal width, 2..=500 columns (default 80).
   */
  cols?: number;
  /**
   * How an interactive operation takes input.
   */
  mode?: "terminal" | "pipe";
  /**
   * Terminal height, 1..=200 rows (default 24).
   */
  rows?: number;
}
export interface StartOutput {
  operation: OperationView;
  replayed: boolean;
}
export interface UrlContent {
  /**
   * The raw bytes, base64, when they are not text.
   */
  bytes_base64?: string | null;
  content_type?: string | null;
  /**
   * Whether this page reached the end of the body.
   */
  eof: boolean;
  next_offset: number;
  offset: number;
  /**
   * The body's length, when the server said it.
   */
  size?: number | null;
  /**
   * The HTTP status code.
   */
  status: number;
  /**
   * The bytes as text, when they are UTF-8 text.
   */
  text?: string | null;
  /**
   * The address that answered, after redirects.
   */
  url: string;
}
export interface UrlReadInput {
  /**
   * Bytes to return, 1..=24576 (default 24576).
   */
  max_bytes?: number | null;
  /**
   * Where to start in the response body (the previous page's `next_offset`).
   */
  offset?: number;
  /**
   * An http or https address.
   */
  url: string;
}
export interface WaitInput {
  /**
   * The operation ID returned by operation_start or run.
   */
  operation_id: string;
  /**
   * Return when output beyond this sequence exists (the cursor you have read up to), as
   * well as when the operation settles. Without it, return only when it settles.
   */
  output_after?: number | null;
  /**
   * Longest to wait, 1..=50000 milliseconds. The answer comes as soon as the operation
   * changes as asked, without polling; at the limit it comes back unchanged.
   */
  timeout_ms: number;
}
/**
 * What `read_xlsx` read.
 */
export interface XlsxContent {
  /**
   * With `values: both`, each formula among these cells, in order.
   */
  formulas?: XlsxFormula[];
  /**
   * The first row in `rows`, counted from 1 as Excel numbers rows (0 when none).
   */
  from_row: number;
  /**
   * The merged ranges that touch these cells (`A1:B2`); a merged range's value is in its
   * first cell.
   */
  merged?: string[];
  /**
   * Pass as `offset` to read on; absent once the range's last row was read.
   */
  next_offset?: number | null;
  /**
   * The workbook's canonical path.
   */
  path: string;
  /**
   * The cells this answer holds (`A1:C10`); empty when it holds none.
   */
  range: string;
  /**
   * The cells, a row per line, as CSV (RFC 4180): a cell holding a comma, a quote or a
   * line break is quoted, a quote doubled; an empty cell is empty. Numbers are as stored
   * (`3`, `0.25`), booleans `TRUE`/`FALSE`, errors as Excel shows them (`#DIV/0!`).
   */
  rows: string;
  /**
   * SHA-256 of the whole file: pass it as `expected_sha256` to edit_xlsx.
   */
  sha256: string;
  /**
   * The sheet read.
   */
  sheet: string;
  /**
   * Every sheet, in the workbook's order, with the rows and columns it uses (from A1 to
   * its last cell holding a value).
   */
  sheets: XlsxSheet[];
  /**
   * The answer stopped at its size bound inside a row: that row is cut, and `next_offset`
   * goes past it (read fewer columns to see all of it).
   */
  truncated?: boolean;
}
/**
 * A formula cell, as `values: both` lists it.
 */
export interface XlsxFormula {
  /**
   * The cell (`C4`).
   */
  cell: string;
  /**
   * The formula, with its `=`.
   */
  formula: string;
}
/**
 * `edit_xlsx`: rows written into a range of an existing workbook, in place or into
 * `output_path`. Only that sheet (and the shared strings) change; every other part of the
 * file (charts, comments, images, styles, other sheets) is kept byte for byte.
 */
export interface XlsxEditInput {
  /**
   * Milliseconds the edit may take, 1000..=120000 (default 60000).
   */
  deadline_ms?: number;
  /**
   * The SHA-256 `path` was read at (read_xlsx's `sha256`): a file changed since is not
   * edited.
   */
  expected_sha256?: string | null;
  /**
   * Write text starting with `=` as text, never as a formula.
   */
  literal_strings?: boolean;
  /**
   * Write the result here instead of replacing `path`.
   */
  output_path?: string | null;
  /**
   * Replace a file already at `output_path`; without it an existing one is refused.
   */
  overwrite?: boolean;
  /**
   * The workbook to change (absolute, `~/...`, or relative to the workspace).
   */
  path: string;
  /**
   * Where the rows go: `Sheet!B2`, `Sheet!A1:C10` (no row or column past it) or a sheet's name
   * (from A1); quote a name with spaces: `'My sheet'!A1`.
   */
  range: string;
  /**
   * The rows to write, from the range's first cell. A value replaces the cell's value and
   * keeps its style; null empties a cell, keeping its style.
   */
  rows: (XlsxCell | null)[][];
}
/**
 * `read_xlsx`: one sheet's cells, a window of rows at a time, as a compact table.
 */
export interface XlsxReadInput {
  /**
   * How a date shows: `iso` (`2026-12-02`, `2026-12-02T09:30:00`; the default) or `serial`
   * (Excel's day number, `46358`).
   */
  dates?: "iso" | "serial";
  /**
   * Milliseconds the read may take, 1000..=120000 (default 60000).
   */
  deadline_ms?: number;
  /**
   * How many rows to read, 1..=1000 (default 100). `next_offset` says where to go on.
   */
  length?: number;
  /**
   * The first row of the range to read, counted from 0 (default 0).
   */
  offset?: number;
  /**
   * The workbook (absolute, `~/...`, or relative to the workspace).
   */
  path: string;
  /**
   * The cells to read: `Sheet!A1:C10`, `A1:C10` (in `sheet`) or a sheet's name; default the
   * whole sheet.
   */
  range?: string | null;
  /**
   * The sheet to read, by name (default the first). A sheet named in `range` wins.
   */
  sheet?: string | null;
  /**
   * A formula cell's `cached` value (default: what the file last computed), its `formulas` text,
   * or `both` (values in `rows`, formulas in `formulas`).
   */
  values?: "cached" | "formulas" | "both";
}
/**
 * `write_xlsx`: a new workbook, its sheets in the order given.
 */
export interface XlsxWriteInput {
  /**
   * Milliseconds the write may take, 1000..=120000 (default 60000).
   */
  deadline_ms?: number;
  /**
   * The SHA-256 the existing file was read at: a file changed since is not replaced.
   */
  expected_sha256?: string | null;
  /**
   * Write text starting with `=` as text, never as a formula.
   */
  literal_strings?: boolean;
  /**
   * Replace a file already at `path`; without it an existing file is refused.
   */
  overwrite?: boolean;
  /**
   * The workbook to write (absolute, `~/...`, or relative to the workspace).
   */
  path: string;
  /**
   * The sheets, in order. With `source_path`, at most one, with no rows: it names the
   * sheet the CSV fills.
   */
  sheets?: XlsxSheetRows[];
  /**
   * A CSV file (UTF-8) whose rows fill the workbook's one sheet, for content larger than one
   * call carries; a cell starting with `=` is a formula unless `literal_strings`.
   */
  source_path?: string | null;
}
/**
 * A sheet a write makes: its name and its rows, from A1.
 */
export interface XlsxSheetRows {
  /**
   * The sheet's name: 1 to 31 characters, none of `[ ] : * ? / \`, unique in the workbook
   * ignoring case.
   */
  name: string;
  /**
   * The rows, from row 1; each row's cells from column A. null leaves a cell empty.
   */
  rows?: (XlsxCell | null)[][];
}
