//! A Vaultix reference: where a connection's secret is kept in Vaultix, never the secret.
//!
//! `vaultix://<project id>/<environment>/<path>#<secret name>`, the closest form to the plan's
//! `vaultix://org/project/env/path#KEY` that Vaultix's API takes: a secret is read with
//! `GET /api/v4/secrets/<secret name>?projectId=&environment=&secretPath=`, by the project's
//! id; the organisation is the hub's machine identity's own, so a reference does not name it.
//! The path is zero or more segments (`/` when none): `vaultix://p1/prod#RESEND_API_KEY`,
//! `vaultix://p1/prod/apps/lovable#RESEND_API_KEY`.

/// The scheme every reference starts with.
pub const SCHEME: &str = "vaultix://";
/// The name the hub's machine identity's client secret is sealed under (`crate::identity::Sealer`).
pub const SEALED_AS: &str = "vaultix.client_secret";
/// The longest reference kept.
pub const MAX_REFERENCE: usize = 512;

/// Where a connection's secret is kept in Vaultix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reference {
    /// The Vaultix project's id.
    pub project: String,
    /// The environment's slug (`dev`, `prod`).
    pub environment: String,
    /// The folder the secret is in, `/` for the environment's top.
    pub path: String,
    /// The secret's name.
    pub name: String,
}

impl std::fmt::Display for Reference {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{SCHEME}{}/{}", self.project, self.environment)?;
        if self.path != "/" {
            f.write_str(&self.path)?;
        }
        write!(f, "#{}", self.name)
    }
}

/// A segment of a reference: letters, digits, `-`, `_` and `.`, never `.` or `..` alone.
fn segment(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 128
        && text != "."
        && text != ".."
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

impl Reference {
    /// The reference `text` names, or what is wrong with it, said without echoing it.
    pub fn parse(text: &str) -> Result<Self, String> {
        let shape = format!(
            "a Vaultix reference is {SCHEME}<project id>/<environment>/<path>#<secret name>, like {SCHEME}p1/prod/apps#RESEND_API_KEY"
        );
        if text.len() > MAX_REFERENCE {
            return Err(format!("{shape}, at most {MAX_REFERENCE} characters"));
        }
        let rest = text.strip_prefix(SCHEME).ok_or_else(|| shape.clone())?;
        let (place, name) = rest.split_once('#').ok_or_else(|| shape.clone())?;
        let mut segments = place.split('/');
        let (Some(project), Some(environment)) = (segments.next(), segments.next()) else {
            return Err(shape);
        };
        let path: Vec<&str> = segments.collect();
        if !segment(project)
            || !segment(environment)
            || !segment(name)
            || !path.iter().all(|part| segment(part))
        {
            return Err(shape);
        }
        Ok(Self {
            project: project.to_string(),
            environment: environment.to_string(),
            path: format!("/{}", path.join("/")),
            name: name.to_string(),
        })
    }
}
