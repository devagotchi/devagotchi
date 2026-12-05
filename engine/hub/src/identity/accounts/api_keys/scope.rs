//! What an API key may do: its scopes, and the one scope each tool needs. A tool with no
//! scope here is refused to every key, so a new tool is closed until it is given one.

use serde::{Deserialize, Serialize};

/// What a key may do. Each tool needs exactly one of these (`scope_for`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Scope {
    #[serde(rename = "catalog.read")]
    CatalogRead,
    #[serde(rename = "machines.read")]
    MachinesRead,
    #[serde(rename = "machines.run")]
    MachinesRun,
    #[serde(rename = "machines.manage")]
    MachinesManage,
    #[serde(rename = "files.read")]
    FilesRead,
    #[serde(rename = "files.write")]
    FilesWrite,
    #[serde(rename = "boards.read")]
    BoardsRead,
    #[serde(rename = "boards.write")]
    BoardsWrite,
    #[serde(rename = "boards.admin")]
    BoardsAdmin,
    #[serde(rename = "approvals.request")]
    ApprovalsRequest,
    #[serde(rename = "words.read")]
    WordsRead,
    #[serde(rename = "words.write")]
    WordsWrite,
}

impl Scope {
    pub const ALL: [Scope; 12] = [
        Scope::CatalogRead,
        Scope::MachinesRead,
        Scope::MachinesRun,
        Scope::MachinesManage,
        Scope::FilesRead,
        Scope::FilesWrite,
        Scope::BoardsRead,
        Scope::BoardsWrite,
        Scope::BoardsAdmin,
        Scope::ApprovalsRequest,
        Scope::WordsRead,
        Scope::WordsWrite,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Scope::CatalogRead => "catalog.read",
            Scope::MachinesRead => "machines.read",
            Scope::MachinesRun => "machines.run",
            Scope::MachinesManage => "machines.manage",
            Scope::FilesRead => "files.read",
            Scope::FilesWrite => "files.write",
            Scope::BoardsRead => "boards.read",
            Scope::BoardsWrite => "boards.write",
            Scope::BoardsAdmin => "boards.admin",
            Scope::ApprovalsRequest => "approvals.request",
            Scope::WordsRead => "words.read",
            Scope::WordsWrite => "words.write",
        }
    }

    /// What it allows, as a person reads it.
    pub fn title(self) -> &'static str {
        match self {
            Scope::CatalogRead => "Read capability and setup catalogs",
            Scope::MachinesRead => "See machines and running jobs",
            Scope::MachinesRun => "Run commands on machines",
            Scope::MachinesManage => "Add and update machines, start setup links",
            Scope::FilesRead => "Read files on machines",
            Scope::FilesWrite => "Write and move files on machines",
            Scope::BoardsRead => "Read boards and notes",
            Scope::BoardsWrite => "Work tickets and leave notes",
            Scope::BoardsAdmin => "Change board settings and webhooks",
            Scope::ApprovalsRequest => "Ask you for approvals",
            Scope::WordsRead => "Look up your words and the dictionary",
            Scope::WordsWrite => "Add and review your words",
        }
    }

    pub fn parse(text: &str) -> Option<Scope> {
        Scope::ALL.into_iter().find(|scope| scope.as_str() == text)
    }
}

/// The scope a tool needs. `None` means no key may call it.
pub fn scope_for(tool: &str) -> Option<Scope> {
    Some(match tool {
        "capabilities_list" => Scope::CatalogRead,
        "machines" | "machines_list" | "my_grants" | "operation_get" | "operation_read" => {
            Scope::MachinesRead
        }
        "operation_wait" | "operation_list" => Scope::MachinesRead,
        "get_config" | "list_processes" | "machine_inspect" => Scope::MachinesRead,
        "get_recent_tool_calls" | "get_usage_stats" | "diagnostics_get" => Scope::MachinesRead,
        "run" | "operation_start" | "operation_cancel" => Scope::MachinesRun,
        "operation_input" | "operation_resize" | "operation_heartbeat" => Scope::MachinesRun,
        "kill_process" | "read_url" => Scope::MachinesRun,
        "set_config_value" => Scope::MachinesManage,
        "machine_add" | "machine_update" | "workflow_list" | "workflow_start"
        | "workflow_status" | "workflow_wait" | "workflow_cancel" => Scope::MachinesManage,
        // The one connection tool a key may call: it holds no key and calls nothing with one,
        // and a key it asks for is typed by the person, signed in (agentic factory flow F4).
        // The others stay closed to keys (`connections-gateway.md`, X3).
        "connection_add" => Scope::MachinesManage,
        "read_file" | "read_multiple_files" | "read_image" => Scope::FilesRead,
        "list_directory" | "get_file_info" | "search_files" => Scope::FilesRead,
        "search_start" | "search_read" | "search_stop" | "search_list" => Scope::FilesRead,
        // `read_pdf` with `page_image` writes a PNG too: `also_needs` asks for files.write then.
        "read_pdf" | "read_xlsx" | "read_docx" => Scope::FilesRead,
        "write_file" | "edit_file" | "create_directory" | "move_file" | "delete_file" => {
            Scope::FilesWrite
        }
        "write_pdf" | "edit_pdf" | "write_xlsx" | "edit_xlsx" | "write_docx" | "edit_docx" => {
            Scope::FilesWrite
        }
        "approval_request" | "approval_wait" | "request_access" | "wait_for_access" => {
            Scope::ApprovalsRequest
        }
        "dictionary_get" | "lexicon_resolve" => Scope::WordsRead,
        "lexicon_propose" | "lexicon_review" | "lexicon_handoff" => Scope::WordsWrite,
        "board_settings" | "board_wake" => Scope::BoardsAdmin,
        "board_attach" | "board_issue_context" | "board_prime" => Scope::BoardsRead,
        "board_ready" | "board_list" | "board_get" | "board_events" => Scope::BoardsRead,
        "board_wait" | "board_inbox" | "board_verify" => Scope::BoardsRead,
        tool if tool.starts_with("board_") => Scope::BoardsWrite,
        _ => return None,
    })
}

/// A second scope a call needs because of what its arguments ask, beyond `scope_for`'s:
/// `read_pdf` with a `page_image` writes a new PNG file, so a key that may only read files
/// may read a PDF's text but not draw its pages into files.
pub fn also_needs(
    tool: &str,
    arguments: Option<&serde_json::Map<String, serde_json::Value>>,
) -> Option<Scope> {
    let asks = |key: &str| {
        arguments
            .and_then(|a| a.get(key))
            .is_some_and(|value| !value.is_null())
    };
    match tool {
        "read_pdf" if asks("page_image") => Some(Scope::FilesWrite),
        _ => None,
    }
}

/// A tool every key may call: it says who the key is and touches nothing.
pub const ALWAYS: [&str; 1] = ["whoami"];
