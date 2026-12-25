//! Who may open `/admin`, and the forms that page posts.

use axum::http::HeaderMap;
use serde::Deserialize;

use crate::{AppState, identity::Subject};

#[derive(Deserialize)]
pub(crate) struct Shown {
    pub(crate) saved: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct SignInForm {
    #[serde(default)]
    pub(crate) client_id: String,
    #[serde(default)]
    pub(crate) client_secret: String,
    #[serde(default)]
    pub(crate) enabled: Option<String>,
    /// An OpenID Connect provider's issuer and button label.
    #[serde(default)]
    pub(crate) issuer: String,
    #[serde(default)]
    pub(crate) label: String,
    /// A new OpenID Connect provider's name (`/admin/sign-in/new`).
    #[serde(default)]
    pub(crate) name: String,
}

#[derive(Deserialize)]
pub(crate) struct AnalyticsForm {
    #[serde(default)]
    pub(crate) url: String,
    #[serde(default)]
    pub(crate) database: String,
    #[serde(default)]
    pub(crate) user: String,
    #[serde(default)]
    pub(crate) password: String,
    #[serde(default)]
    pub(crate) enabled: Option<String>,
}

/// The hub's owner behind this request, or on a hosted hub an account whose roles include
/// `settings:manage` (`crate::identity::authz`): who runs the hub's settings, by the panel's own session on
/// a hosted hub (ADR 0011, `crate::commercial::tenancy::web::roles::runner`).
pub(crate) async fn owner(state: &AppState, headers: &HeaderMap) -> Option<Subject> {
    state.passkeys.as_ref()?;
    let crate::ui::web::routes::Who::Person(subject) =
        crate::commercial::tenancy::web::roles::runner(state, headers).await
    else {
        return None;
    };
    runs_settings(state, &subject.id).then_some(subject)
}

/// Whether this person may see the settings: what the You page asks.
pub(crate) fn is_owner(state: &AppState, subject: &Subject) -> bool {
    state.passkeys.is_some() && runs_settings(state, &subject.id)
}

fn runs_settings(state: &AppState, subject: &str) -> bool {
    crate::identity::authz::http::can(
        state,
        subject,
        crate::identity::authz::model::Permission::SettingsManage,
    )
}

/// Owner-only pages preserve a failed session lookup as 503, rather than hiding it.
pub(crate) async fn required(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<Subject, axum::response::Response> {
    use crate::ui::web::routes::{Who, unavailable};
    match crate::commercial::tenancy::web::roles::runner(state, headers).await {
        Who::Person(subject) => {
            if is_owner(state, &subject) {
                Ok(subject)
            } else {
                Err(crate::commercial::tenancy::web::operator::hidden())
            }
        }
        Who::SignedOut | Who::NotSetUp => Err(crate::commercial::tenancy::web::operator::hidden()),
        Who::Unavailable => Err(unavailable()),
    }
}
