//! Which fields each kind of account is asked, as data (POA&M 325; the operator, 2026-12-25: no
//! hardcoding, the established commercial process): a declarative account profile, the pattern of
//! Keycloak's declarative User Profile (each attribute required, or not, per role and scope),
//! Clerk's sign-up fields (each one required, optional or off) and Auth0's custom sign-up fields.
//! Each field of a kind of account says [`Ask::Required`], [`Ask::Asked`] (optional) or
//! [`Ask::NotAsked`]; a plan's customers may differ from every customer's, field by field.
//!
//! The defaults are today's rule (ADR 0020 point 5 and its amendment of 2026-12-25): a customer is
//! asked everything; staff (the owner and anyone holding a staff role) a username, an email and
//! their names, and no age. Some fields are locked by the product ([`locked`]) and are never
//! settable. The age attestation keeps its thresholds (18, or 16 on a free plan,
//! `Accounts::age_for_plan`): the rule says only whether it is asked. The wire types derive
//! `specta::Type` under the crate's `typescript` feature. No IO here.

use devagotchi_contracts::BridgeError;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Cloud Admin › Settings › Sign-up fields (`apps/web/src/routes/(cloud)/cloud/settings/fields/`).
pub const FIELDS_PATH: &str = "/cloud/settings/fields";
/// The event each change is on the home tenant's chain as.
pub const CHANGED_EVENT: &str = "identity.fields_changed";
/// The most changes one save carries: every field of every row, with room to spare.
pub const CHANGES_MAX: usize = 256;
/// The latest changes the page lists.
pub const HISTORY_MAX: u32 = 20;

/// Whether a field is asked of a kind of account.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum Ask {
    /// Asked, and an account is not made or finished without it.
    Required,
    /// Asked, and may be left empty.
    Asked,
    /// Not shown, and nothing given for it is kept.
    NotAsked,
}

impl Ask {
    pub const ALL: [Ask; 3] = [Ask::Required, Ask::Asked, Ask::NotAsked];

    pub fn as_str(self) -> &'static str {
        match self {
            Ask::Required => "required",
            Ask::Asked => "asked",
            Ask::NotAsked => "not_asked",
        }
    }

    pub fn parse(word: &str) -> Option<Ask> {
        Ask::ALL.into_iter().find(|ask| ask.as_str() == word)
    }

    /// Shown on the form, required or not.
    pub fn asked(self) -> bool {
        self != Ask::NotAsked
    }

    pub fn required(self) -> bool {
        self == Ask::Required
    }
}

/// A field an account says about its person.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum AccountField {
    FirstName,
    LastName,
    Username,
    Email,
    /// The age attestation: what was attested, never a date of birth.
    Age,
}

impl AccountField {
    /// Every field, in the order a form asks them.
    pub const ALL: [AccountField; 5] = [
        AccountField::FirstName,
        AccountField::LastName,
        AccountField::Username,
        AccountField::Email,
        AccountField::Age,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            AccountField::FirstName => "first_name",
            AccountField::LastName => "last_name",
            AccountField::Username => "username",
            AccountField::Email => "email",
            AccountField::Age => "age",
        }
    }

    pub fn parse(word: &str) -> Option<AccountField> {
        AccountField::ALL
            .into_iter()
            .find(|field| field.as_str() == word)
    }

    /// The field in words, for a refusal.
    fn words(self) -> &'static str {
        match self {
            AccountField::FirstName => "The first name",
            AccountField::LastName => "The last name",
            AccountField::Username => "The username",
            AccountField::Email => "The email",
            AccountField::Age => "The age attestation",
        }
    }
}

/// The kinds of account a profile is declared for.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum AccountKind {
    /// Everyone with a space of their own: a stranger's sign-up, an invite, a customer staff add.
    Customer,
    /// The owner, and anyone holding a staff role.
    Staff,
}

impl AccountKind {
    pub const ALL: [AccountKind; 2] = [AccountKind::Customer, AccountKind::Staff];

    pub fn as_str(self) -> &'static str {
        match self {
            AccountKind::Customer => "customer",
            AccountKind::Staff => "staff",
        }
    }

    pub fn parse(word: &str) -> Option<AccountKind> {
        AccountKind::ALL
            .into_iter()
            .find(|kind| kind.as_str() == word)
    }
}

/// What one kind of account is asked, field by field: on the wire, for the forms that ask them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct FieldAsks {
    pub first_name: Ask,
    pub last_name: Ask,
    pub username: Ask,
    pub email: Ask,
    pub age: Ask,
}

impl FieldAsks {
    /// What `kind` is asked when nobody changed it: today's rule.
    pub const fn default_for(kind: AccountKind) -> FieldAsks {
        let age = match kind {
            AccountKind::Customer => Ask::Required,
            AccountKind::Staff => Ask::NotAsked,
        };
        FieldAsks {
            first_name: Ask::Required,
            last_name: Ask::Required,
            username: Ask::Required,
            email: Ask::Required,
            age,
        }
    }

    pub fn of(&self, field: AccountField) -> Ask {
        match field {
            AccountField::FirstName => self.first_name,
            AccountField::LastName => self.last_name,
            AccountField::Username => self.username,
            AccountField::Email => self.email,
            AccountField::Age => self.age,
        }
    }

    fn set(&mut self, field: AccountField, ask: Ask) {
        match field {
            AccountField::FirstName => self.first_name = ask,
            AccountField::LastName => self.last_name = ask,
            AccountField::Username => self.username = ask,
            AccountField::Email => self.email = ask,
            AccountField::Age => self.age = ask,
        }
    }
}

/// Why a field is locked by the product, for the page to say in plain words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum LockReason {
    /// The email: password resets and welcome links go to it, and it signs in.
    SignIn,
    /// The username: the operator's rule of 2026-12-22, "we require both [username and email]",
    /// each signing in with the password.
    BothSignIn,
    /// Staff's age: the operator's side asks no customer field such as age (ADR 0020, amended
    /// 2026-12-25).
    StaffNoAge,
}

/// What `field` is held to for `kind` whatever is set, and why; `None` when it is the operator's to
/// set. Email is required of every kind; the username too, while the operator's rule of 2026-12-22
/// stands; staff are asked no age.
pub fn locked(kind: AccountKind, field: AccountField) -> Option<(Ask, LockReason)> {
    match (kind, field) {
        (_, AccountField::Email) => Some((Ask::Required, LockReason::SignIn)),
        (_, AccountField::Username) => Some((Ask::Required, LockReason::BothSignIn)),
        (AccountKind::Staff, AccountField::Age) => Some((Ask::NotAsked, LockReason::StaffNoAge)),
        _ => None,
    }
}

/// The refusal of a change to a locked field, in plain words.
pub fn locked_refusal(field: AccountField, why: LockReason) -> BridgeError {
    let because = match why {
        LockReason::SignIn => {
            "is always required: password resets and welcome links go to it, and people sign in with it"
        }
        LockReason::BothSignIn => {
            "is always required: people sign in with their username or their email, and every account has both"
        }
        LockReason::StaffNoAge => {
            "is never asked of staff: the operator's side asks no customer field such as age"
        }
    };
    BridgeError::new(
        "field_locked",
        format!("{} {because}. Nothing was changed.", field.words()),
    )
}

/// One field of one row as staff set it: its kind, the plan whose customers it is for (`None`:
/// every customer, or staff), and what it asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kept {
    pub kind: AccountKind,
    pub plan: Option<String>,
    pub field: AccountField,
    pub ask: Ask,
}

/// What an account of `kind` on `plan` is asked: the defaults, what staff set for every account of
/// that kind, then for a customer what they set for the plan, and the locks over all of it.
pub fn resolve(kept: &[Kept], kind: AccountKind, plan: Option<&str>) -> FieldAsks {
    let mut asks = FieldAsks::default_for(kind);
    let row = |cell: &&Kept, plan: Option<&str>| cell.kind == kind && cell.plan.as_deref() == plan;
    for cell in kept.iter().filter(|cell| row(cell, None)) {
        asks.set(cell.field, cell.ask);
    }
    if let (AccountKind::Customer, Some(plan)) = (kind, plan) {
        for cell in kept.iter().filter(|cell| row(cell, Some(plan))) {
            asks.set(cell.field, cell.ask);
        }
    }
    for field in AccountField::ALL {
        if let Some((ask, _)) = locked(kind, field) {
            asks.set(field, ask);
        }
    }
    asks
}

/// What one cell is set to as kept: a row's own value, `None` when nothing is kept for it.
pub fn kept_of(
    kept: &[Kept],
    kind: AccountKind,
    plan: Option<&str>,
    field: AccountField,
) -> Option<Ask> {
    kept.iter()
        .find(|cell| cell.kind == kind && cell.plan.as_deref() == plan && cell.field == field)
        .map(|cell| cell.ask)
}

/// One cell of the page's table: what it is set to (`None` on a plan's row: as for every customer),
/// what it asks now, and why it is locked if it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct FieldCell {
    pub field: AccountField,
    pub ask: Option<Ask>,
    pub asks: Ask,
    pub locked: Option<LockReason>,
}

/// One row of the table: a kind of account, the plan whose customers it is for, the age its age
/// attestation is held to, and its fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct FieldsRow {
    pub kind: AccountKind,
    pub plan: Option<String>,
    pub plan_name: Option<String>,
    pub age: u8,
    pub cells: Vec<FieldCell>,
}

/// One change as the chain recorded it: who and when, and the cell it set (`ask` `None`: a plan's
/// cell back to what every customer is asked).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct FieldsChange {
    /// RFC 3339.
    pub at: String,
    pub by: String,
    /// Whether the person reading made it.
    pub you: bool,
    pub kind: AccountKind,
    pub plan: Option<String>,
    pub field: AccountField,
    pub ask: Option<Ask>,
}

/// `GET /api/v1/identity/fields`: the table (every customer, each plan of the site, staff), the
/// latest changes, and whether the person reading changes it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct FieldsAnswer {
    pub rows: Vec<FieldsRow>,
    pub changes: Vec<FieldsChange>,
    pub can_change: bool,
}

/// One cell to set: its kind, the plan whose customers it is for (`None`: every customer, or
/// staff), its field and what it asks (`None`, on a plan's row only: as for every customer).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct FieldChange {
    pub kind: AccountKind,
    #[serde(default)]
    pub plan: Option<String>,
    pub field: AccountField,
    #[serde(default)]
    pub ask: Option<Ask>,
}

/// `POST /api/v1/identity/fields`: the cells to change, all or none; the rest stay as they are.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct FieldsSet {
    pub changes: Vec<FieldChange>,
}

/// A change as the chain keeps it: `<kind>[:<plan>] <field> = <ask>`, `as_customers` for a plan's
/// cell put back.
pub fn detail_of(change: &FieldChange) -> String {
    let target = match &change.plan {
        Some(plan) => format!("{}:{plan}", change.kind.as_str()),
        None => change.kind.as_str().to_string(),
    };
    let ask = change.ask.map_or("as_customers", Ask::as_str);
    format!("{target} {} = {ask}", change.field.as_str())
}

/// A chain's detail read back as the change it records; `None` for one this code cannot read.
pub fn change_of(detail: &str) -> Option<FieldChange> {
    let (target, rest) = detail.split_once(' ')?;
    let (field, ask) = rest.split_once(" = ")?;
    let (kind, plan) = match target.split_once(':') {
        Some((kind, plan)) => (kind, Some(plan.to_string())),
        None => (target, None),
    };
    Some(FieldChange {
        kind: AccountKind::parse(kind)?,
        plan,
        field: AccountField::parse(field)?,
        ask: match ask {
            "as_customers" => None,
            word => Some(Ask::parse(word)?),
        },
    })
}
