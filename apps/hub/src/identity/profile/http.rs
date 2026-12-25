//! The profile's typed endpoints (`.ai/engine/patterns/api.md`), listed in identity's `ENDPOINTS` and
//! mounted by identity's `routes()`:
//!
//! - [`IDENTITY_PROFILE_GET`]: the signed-in person's username, name and email, and whether
//!   Google can fill them.
//! - [`IDENTITY_USERNAME_CHECK`]: whether a username is free, theirs, taken or not one, as the
//!   person types it.
//! - [`IDENTITY_PROFILE_SET`]: keep the username, name and email they chose.
//!
//! Who is asking comes from the browser's session, never from the request; a change comes from
//! this hub's own page only.

use axum::{
    Json, Router,
    extract::{Query, State, rejection::JsonRejection, rejection::QueryRejection},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use devagotchi_contracts::{Ai, BridgeError, Endpoint, HttpMethod};

use super::fields::model::{AccountKind, FieldAsks};
use super::model::{
    GoogleFill, ProfileAnswer, ProfileSet, UsernameAnswer, UsernameQuery, UsernameState,
    WELCOME_PATH,
};
use crate::AppState;
use crate::identity::Subject;
use crate::identity::accounts::profile::{self, Profile};
use crate::identity::http::{refuse, unavailable};
use crate::identity::web::passkeys::HubSignIn;
use crate::ui::web::routes::{Who, who};

const AI: Ai = Ai::PersonOnly("a person's profile is theirs to set, in their own browser");

/// `identity_profile_get`.
pub const IDENTITY_PROFILE_GET: Endpoint = Endpoint {
    name: "identity_profile_get",
    method: HttpMethod::Get,
    path: "/api/v1/identity/profile",
    input: None,
    output: "ProfileAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "issuer_unavailable",
    ],
    ai: AI,
    gate: None,
};

/// `identity_username_check`.
pub const IDENTITY_USERNAME_CHECK: Endpoint = Endpoint {
    name: "identity_username_check",
    method: HttpMethod::Get,
    path: "/api/v1/identity/username",
    input: Some("UsernameQuery"),
    output: "UsernameAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "issuer_unavailable",
        "invalid_request",
    ],
    ai: AI,
    gate: None,
};

/// `identity_profile_set`.
pub const IDENTITY_PROFILE_SET: Endpoint = Endpoint {
    name: "identity_profile_set",
    method: HttpMethod::Post,
    path: "/api/v1/identity/profile",
    input: Some("ProfileSet"),
    output: "ProfileAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "issuer_unavailable",
        "invalid_request",
        "invalid_username",
        "username_reserved",
        "username_taken",
        "invalid_name",
        "invalid_email",
        "too_young",
    ],
    ai: AI,
    gate: None,
};

/// The signed-in person and the hub's sign-in, or the refusal.
async fn person(
    state: &AppState,
    headers: &HeaderMap,
    changing: bool,
) -> Result<(std::sync::Arc<HubSignIn>, Subject), Response> {
    let site = headers
        .get("sec-fetch-site")
        .and_then(|value| value.to_str().ok());
    let foreign = site.is_some_and(|site| site != "same-origin")
        || changing && !crate::ui::web::from_this_hub(headers, &state.hub.config);
    if foreign {
        return Err(refuse(
            StatusCode::FORBIDDEN,
            "not_from_this_hub",
            "Only this hub's own pages read or change your profile.",
            WELCOME_PATH,
        ));
    }
    let Some(hub) = state.passkeys.clone() else {
        return Err(refuse(
            StatusCode::NOT_FOUND,
            "not_found",
            "This hub has no accounts of its own.",
            "/",
        ));
    };
    match who(state, headers).await {
        Who::Person(subject) => Ok((hub, subject)),
        Who::SignedOut => Err(refuse(
            StatusCode::UNAUTHORIZED,
            "sign_in_required",
            "Sign in to finish your account.",
            &format!("/auth/login?return_to={WELCOME_PATH}"),
        )),
        Who::NotSetUp => Err(refuse(
            StatusCode::NOT_FOUND,
            "not_found",
            "This hub has no browser sign-in.",
            "/",
        )),
        Who::Unavailable => Err(unavailable()),
    }
}

fn answer(body: impl serde::Serialize) -> Response {
    ([(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}

/// `profile` as the page reads it, with what Google can fill on this hub, the age it asks for and
/// what its kind of account is asked.
fn shown(
    hub: &HubSignIn,
    profile: Profile,
    (age_required, fields): (u8, FieldAsks),
) -> ProfileAnswer {
    let offered = hub.providers.get("google").is_some();
    ProfileAnswer {
        username: profile.username,
        name: profile.name,
        email: profile.email,
        email_verified: profile.email_verified,
        sign_in_email: profile.sign_in_email,
        google: GoogleFill {
            offered,
            linked: profile.google,
            href: (offered && !profile.google)
                .then(|| "/auth/provider/google?return_to=%2Fwelcome&link=1".to_string()),
        },
        first_name: profile.first_name,
        last_name: profile.last_name,
        age_attested: profile.age_attested.is_some(),
        age_required,
        passkeys: profile.passkeys,
        fields,
    }
}

/// The age `subject`'s account asks for, and what its kind of account is asked (the one rule,
/// `Accounts::fields_for`).
async fn age_of(hub: &HubSignIn, subject: &Subject) -> Result<(u8, FieldAsks), BridgeError> {
    let accounts = hub.accounts();
    match accounts.get(&subject.id).await? {
        Some(account) => Ok((
            accounts.age_for_account(&account).await?,
            accounts.fields_of_account(&account).await?,
        )),
        None => Ok((
            crate::identity::accounts::signup::model::ADULT_AGE,
            accounts.fields_for(AccountKind::Customer, None).await?,
        )),
    }
}

/// The name an account is shown by when its person gave no name: the one it has, unless it is a
/// stand-in a new account carries, else its username.
fn unnamed(account: &crate::identity::accounts::Account, username: &str) -> String {
    let stand_in = [
        crate::identity::accounts::identities::UNNAMED,
        crate::identity::accounts::claim::DEFAULT_NAME,
        "",
    ];
    if stand_in.contains(&account.name.trim()) {
        username.trim().to_ascii_lowercase()
    } else {
        account.name.clone()
    }
}

fn store_failed(error: &BridgeError) -> Response {
    tracing::error!(target: "hub", "profile: {}", error.message);
    unavailable()
}

/// [`IDENTITY_PROFILE_GET`].
pub async fn identity_profile_get(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let (hub, subject) = match person(&state, &headers, false).await {
        Ok(found) => found,
        Err(refusal) => return refusal,
    };
    let age = match age_of(&hub, &subject).await {
        Ok(age) => age,
        Err(error) => return store_failed(&error),
    };
    match hub.accounts().profile(&subject.id).await {
        Ok(Some(profile)) => answer(shown(&hub, profile, age)),
        Ok(None) => refuse(
            StatusCode::NOT_FOUND,
            "not_found",
            "Your account is not here any more.",
            "/",
        ),
        Err(error) => store_failed(&error),
    }
}

/// [`IDENTITY_USERNAME_CHECK`]. A name that is not one is an answer, not a refusal: the field
/// says why as it is typed.
pub async fn identity_username_check(
    State(state): State<AppState>,
    headers: HeaderMap,
    query: Result<Query<UsernameQuery>, QueryRejection>,
) -> Response {
    let (hub, subject) = match person(&state, &headers, false).await {
        Ok(found) => found,
        Err(refusal) => return refusal,
    };
    let Ok(Query(query)) = query else {
        return refuse(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "Say which name to check.",
            WELCOME_PATH,
        );
    };
    let typed = query.name.trim().to_ascii_lowercase();
    let name = match profile::check_username(&query.name) {
        Ok(name) => name,
        Err(error) => {
            let state = if error.code == "username_reserved" {
                UsernameState::Reserved
            } else {
                UsernameState::Invalid
            };
            return answer(UsernameAnswer {
                name: typed,
                state,
                message: error.message,
            });
        }
    };
    match hub.accounts().username_state(&subject.id, &name).await {
        Ok(held) => {
            let (state, message) = match held {
                profile::UsernameState::Free => (
                    UsernameState::Free,
                    format!("{name} is free: it is yours if you save"),
                ),
                profile::UsernameState::Yours => {
                    (UsernameState::Yours, format!("{name} is already yours"))
                }
                profile::UsernameState::Taken => (
                    UsernameState::Taken,
                    format!("{name} is taken; choose another"),
                ),
            };
            answer(UsernameAnswer {
                name,
                state,
                message,
            })
        }
        Err(error) => store_failed(&error),
    }
}

/// [`IDENTITY_PROFILE_SET`].
pub async fn identity_profile_set(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<ProfileSet>, JsonRejection>,
) -> Response {
    let (hub, subject) = match person(&state, &headers, true).await {
        Ok(found) => found,
        Err(refusal) => return refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => {
            return refuse(
                StatusCode::BAD_REQUEST,
                "invalid_request",
                &rejection.body_text(),
                WELCOME_PATH,
            );
        }
    };
    let accounts = hub.accounts();
    let account = match accounts.get(&subject.id).await {
        Ok(Some(account)) => account,
        Ok(None) => {
            return refuse(
                StatusCode::NOT_FOUND,
                "not_found",
                "Your account is not here any more.",
                "/",
            );
        }
        Err(error) => return store_failed(&error),
    };
    // The names and the age first, as this kind of account asks them: someone under the age it
    // asks for is refused before anything is kept.
    let age = input.age.map(|age| age.band());
    let done = accounts
        .complete(&account, &input.first_name, &input.last_name, age)
        .await;
    let done = match done {
        Ok(named) => {
            let name = named.unwrap_or_else(|| unnamed(&account, &input.username));
            accounts
                .set_profile(&subject.id, &input.username, &name, input.email.as_deref())
                .await
        }
        Err(error) => Err(error),
    };
    let done = match done {
        // Every account has an email: the password's login, or the one given here.
        Ok(profile) if profile.email.is_none() && profile.sign_in_email.is_none() => {
            Err(BridgeError::new("invalid_email", "an email is required"))
        }
        other => other,
    };
    match done {
        Ok(profile) => match age_of(&hub, &subject).await {
            Ok(age) => answer(shown(&hub, profile, age)),
            Err(error) => store_failed(&error),
        },
        Err(error)
            if matches!(
                error.code.as_str(),
                "invalid_username"
                    | "username_reserved"
                    | "invalid_name"
                    | "invalid_email"
                    | "invalid_account"
                    | "too_young"
            ) =>
        {
            let code = if error.code == "invalid_account" {
                "invalid_name"
            } else {
                error.code.as_str()
            };
            refuse(StatusCode::BAD_REQUEST, code, &error.message, WELCOME_PATH)
        }
        Err(error) if error.code == "username_taken" => refuse(
            StatusCode::CONFLICT,
            "username_taken",
            &error.message,
            WELCOME_PATH,
        ),
        Err(error) => store_failed(&error),
    }
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(
            IDENTITY_PROFILE_GET.path,
            get(identity_profile_get).post(identity_profile_set),
        )
        .route(IDENTITY_USERNAME_CHECK.path, get(identity_username_check))
}
