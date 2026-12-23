//! The scaffolds, a file per subject: a new domain, a new endpoint.

mod domain;
mod endpoint;

/// A small taxonomy, as a repository's `.ai/taxonomy.toml` would hold it: the domain template,
/// a live kind of plans and an archive, and two categories.
const TAXONOMY_TEXT: &str = "root = \".ai\"\nfiles = [\"README.md\", \"poam.md\"]\nevery = \"every\"\n\
template = \".ai/engine/contracts/domain-template\"\n\n\
[[kinds]]\nfolder = \"plans\"\ntitle = \"plans\"\nholds = \"Plans\"\n\
statuses = [\"proposed\", \"active\"]\ntypes = [\"plan\"]\n\n\
[[kinds]]\nfolder = \"archive\"\ntitle = \"archive\"\nholds = \"Done\"\n\
statuses = [\"done\"]\ntypes = [\"plan\"]\n\n\
[[categories]]\nname = \"commercial\"\ntitle = \"Commercial\"\nholds = \"The shop\"\n\n\
[[categories]]\nname = \"engine\"\ntitle = \"Engine\"\nholds = \"The plumbing\"\n";
