//! The page's keys: a link's one-time code, spent the first time it is opened, for a session the
//! browser then holds in a cookie only this page's address reads. Both are 32 random bytes; only
//! this process holds them, and they end with it.

use std::{collections::HashMap, sync::Mutex};

use base64::Engine;

/// How long a link works before it is opened.
pub const LINK_MS: u64 = 15 * 60 * 1000;
/// How long a page's session lasts.
pub const SESSION_MS: u64 = 12 * 60 * 60 * 1000;

/// 32 random bytes as URL-safe base64, or why there are none.
pub fn random() -> Result<String, String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|error| error.to_string())?;
    Ok(base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes))
}

#[derive(Default)]
pub struct Tokens {
    /// A link's code: its run and when it lapses.
    links: Mutex<HashMap<String, (String, u64)>>,
    /// A session: its run and when it lapses.
    sessions: Mutex<HashMap<String, (String, u64)>>,
}

impl Tokens {
    /// A new link's code for `run`.
    pub fn link(&self, run: &str, now: u64) -> Result<String, String> {
        let code = random()?;
        let mut links = self.links.lock().map_err(|_| "poisoned".to_string())?;
        links.retain(|_, (_, until)| *until > now);
        links.insert(code.clone(), (run.to_string(), now + LINK_MS));
        Ok(code)
    }

    /// Spend `code` for `run`: a new session when it is live, `None` when it is unknown, used,
    /// lapsed or another run's (a code is spent by any try, so it is never tried twice).
    pub fn spend(&self, run: &str, code: &str, now: u64) -> Option<String> {
        let (owner, until) = self.links.lock().ok()?.remove(code)?;
        if owner != run || until <= now {
            return None;
        }
        let session = random().ok()?;
        let mut sessions = self.sessions.lock().ok()?;
        sessions.retain(|_, (_, until)| *until > now);
        sessions.insert(session.clone(), (run.to_string(), now + SESSION_MS));
        Some(session)
    }

    /// Whether `session` opens `run`'s page now.
    pub fn opens(&self, run: &str, session: &str, now: u64) -> bool {
        self.sessions
            .lock()
            .ok()
            .and_then(|sessions| sessions.get(session).cloned())
            .is_some_and(|(owner, until)| owner == run && until > now)
    }
}
