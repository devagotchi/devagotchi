//! What a rule is, once read and checked: the fields of `rule.toml` as types.

use std::{collections::BTreeMap, path::PathBuf};

use serde::Deserialize;

/// One rule: `<boundary>/.ai/rules/<category>/<name>/rule.toml`.
#[derive(Debug, Clone)]
pub struct Rule {
    /// `<category>.<name>`, the rule folder's own name after its category.
    pub id: String,
    pub category: String,
    /// The operator's words.
    pub statement: String,
    /// Why, with the upstream practice it follows.
    pub why: String,
    /// The upstream references; empty only when `why` says there is none.
    pub sources: Vec<String>,
    pub severity: Severity,
    pub status: Status,
    pub version: u32,
    pub scope: ScopeSpec,
    pub check: Check,
    pub guidance: Guidance,
    pub approval: Option<Approval>,
    /// The rule's folder, on disk.
    pub folder: PathBuf,
    /// The rule's folder from the repository root, `/`-separated.
    pub folder_path: String,
}

impl Rule {
    /// `rule.toml`, from the repository root.
    pub fn file(&self) -> String {
        format!("{}/rule.toml", self.folder_path)
    }

    /// `baseline.txt` beside `rule.toml`, from the repository root.
    pub fn baseline_file(&self) -> String {
        format!("{}/baseline.txt", self.folder_path)
    }

    pub fn baseline_path(&self) -> PathBuf {
        self.folder.join("baseline.txt")
    }

    pub fn examples(&self, which: &str) -> PathBuf {
        self.folder.join("examples").join(which)
    }

    pub fn is_enforced(&self) -> bool {
        self.status == Status::Enforced
    }

    pub fn in_folder(&self, path: &str) -> bool {
        path == self.folder_path
            || path
                .strip_prefix(self.folder_path.as_str())
                .is_some_and(|rest| rest.starts_with('/'))
    }
}

/// How a violation counts: an error fails the check; a warning is reported and does not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
        }
    }
}

/// Where a rule is in its life. Only an enforced rule fails `bebop check`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Proposed,
    Approved,
    Enforced,
    Retired,
}

/// The paths a rule covers, as globs from the repository root.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScopeSpec {
    pub include: Vec<String>,
    #[serde(default)]
    pub exclude: Vec<String>,
}

/// What a finding tells its reader. `expected` and `fix` may name the finding's own values as
/// `{name}` (each engine lists the names it gives, [`crate::engines::vars`]).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Guidance {
    pub expected: String,
    pub fix: String,
    /// A real path in the repository that shows the rule kept.
    pub example: String,
}

/// Who approved the rule, and when (required once it is approved or enforced).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Approval {
    pub by: String,
    pub date: String,
}

/// The engine a rule runs, with its parameters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Check {
    /// A file in scope holds at most `max` lines, counted as `wc -l` counts them.
    MaxLines { max: usize },
    /// No Rust module is both `<x>.rs` and a folder `<x>/` of Rust files.
    ModuleHome,
    /// No file in scope has a name these globs match.
    ForbiddenFileName { patterns: Vec<String> },
    /// No folder in scope has one of these names.
    ForbiddenFolderName { names: Vec<String> },
    /// Every folder in scope is named in this case.
    FolderCase { case: Case },
    /// Every crate's package name is `prefix` and its folder's name.
    CrateNameMatchesFolder { prefix: String },
    /// The top-level folders in scope are exactly these.
    LayerFolders { allowed: Vec<String> },
    /// Inside each root, a domain holds only its role files and folders.
    DomainRoleFiles {
        roots: Vec<String>,
        allowed_files: Vec<String>,
        allowed_dirs: Vec<String>,
    },
    /// Every workspace member `manifest` names is inside the build context `ignore_file` lets in.
    MembersInBuildContext {
        manifest: String,
        ignore_file: String,
    },
    /// No file in scope holds one of these texts, as written.
    ForbiddenText { texts: Vec<String> },
    /// Every file in scope holds these texts, as written, in this order.
    RequiredText { texts: Vec<String> },
    /// Every file in scope is listed in each listing (`{folder}`: the folder that holds it).
    ListedIn { listings: Vec<Listing> },
    /// Every table the migrations in scope leave carries one of these prefixes, by domain.
    TablePrefix {
        prefixes: BTreeMap<String, Vec<String>>,
        /// The page that states the rule in prose, whose list `bebop new domain` extends.
        page: Option<String>,
    },
    /// Every document in a sub-folder with statuses (as the taxonomy in `taxonomy` names
    /// them) starts with front matter that holds `status`, `area` (its category), `kind` and
    /// `updated`, and a `superseded-by` that names a path in the tree.
    FrontMatter { taxonomy: String },
    /// Every file in a numbered sub-folder of the taxonomy in `taxonomy` is a numbered decision
    /// record, numbered once, with its status, the categories it governs and what it decides;
    /// from `sections.from` on, with its title line and its sections in order.
    DecisionRecords {
        taxonomy: String,
        sections: Option<Sections>,
    },
    /// Every relative Markdown link in scope leads to a file or folder in the tree.
    LinksResolve,
    /// Every folder under the taxonomy's root has its card, and every card's generated block is
    /// what `bebop map` writes (`crate::map::cards`); so is every skill the taxonomy names
    /// (`crate::map::skills`), and the crate map when `crates` names its page
    /// (`crate::map::crates`).
    CardsCurrent {
        taxonomy: String,
        crates: Option<CrateMap>,
    },
    /// No document in scope links into a folder `folder` (a glob) matches, except in its
    /// generated blocks.
    NoLinksInto { folder: String },
    /// Every document has its place in the taxonomy in `file`, every folder its card, and every
    /// code unit its category.
    Taxonomy { file: String },
    /// Every path a file in scope mentions that starts with one of `prefixes` exists.
    MentionsResolve { prefixes: Vec<String> },
}

/// The page whose generated block maps every crate of the workspace (`[check.crates]`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrateMap {
    /// The page, from the repository root; its layers table names each layer as `` | `<layer>/` | ``.
    pub page: String,
    /// The workspace's manifest, whose `[workspace] members` are the crates.
    pub manifest: String,
}

/// The sections a decision record holds from a number on (`[check.sections]`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sections {
    /// The first record number held to them; the records before it keep their own shapes.
    pub from: u32,
    /// What the title line starts with after `# `, `{number}` the record's four digits.
    pub title: String,
    /// The `## ` sections, in their order.
    pub order: Vec<String>,
    /// The sections of `order` that appear only when they apply.
    #[serde(default)]
    pub optional: Vec<String>,
    /// A `## ` heading after the sections that starts with this is an amendment.
    pub amendment: String,
}

/// Where a file in scope must be listed: in `file`, as `text` with `{folder}` filled.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Listing {
    pub file: String,
    pub text: String,
}

impl Check {
    pub fn engine(&self) -> &'static str {
        match self {
            Check::MaxLines { .. } => "max_lines",
            Check::ModuleHome => "module_home",
            Check::ForbiddenFileName { .. } => "forbidden_file_name",
            Check::ForbiddenFolderName { .. } => "forbidden_folder_name",
            Check::FolderCase { .. } => "folder_case",
            Check::CrateNameMatchesFolder { .. } => "crate_name_matches_folder",
            Check::LayerFolders { .. } => "layer_folders",
            Check::DomainRoleFiles { .. } => "domain_role_files",
            Check::MembersInBuildContext { .. } => "members_in_build_context",
            Check::ForbiddenText { .. } => "forbidden_text",
            Check::RequiredText { .. } => "required_text",
            Check::ListedIn { .. } => "listed_in",
            Check::TablePrefix { .. } => "table_prefix",
            Check::FrontMatter { .. } => "front_matter",
            Check::DecisionRecords { .. } => "decision_records",
            Check::LinksResolve => "links_resolve",
            Check::CardsCurrent { .. } => "cards_current",
            Check::NoLinksInto { .. } => "no_links_into",
            Check::Taxonomy { .. } => "taxonomy",
            Check::MentionsResolve { .. } => "mentions_resolve",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Case {
    Kebab,
}
