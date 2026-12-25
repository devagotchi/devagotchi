//! A person's phone notifications as the typed API gives them (`notify/http.rs`), for the app's
//! opt-in (`apps/web/src/coldlight/patterns/PushOptIn`): whether this hub can notify, the key a browser
//! subscribes with, how many of the person's phones it notifies, and the test that proves it.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::ops::flags::model::{Flag, release};

/// Phone notifications, off on the hosted service until a push is proven on a real phone
/// (POA&M 14): the opt-in's endpoints answer `not_available`, and the app says so.
pub const PUSH: Flag = release(
    "notify.push",
    "Phone notifications: turning them on for a device, and a test approval.",
    "Phone notifications are not available on this hub yet. What waits for you is on Asks.",
);

/// The flags notify declares (`crate::ops::flags`).
pub const FLAGS: &[Flag] = &[PUSH];

/// `GET /api/v1/notify/push`: what the person's browser needs to turn notifications on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct PushAnswer {
    /// Whether this hub sends notifications at all: a hub with no push set up says false, and the
    /// app says so rather than offering a switch that cannot work.
    pub available: bool,
    /// The hub's public VAPID key, base64url, which `PushManager.subscribe` takes as its
    /// `applicationServerKey`. None when the hub sends no notifications.
    pub public_key: Option<String>,
    /// How many of this person's phones and browsers the hub notifies now.
    pub phones: u32,
}

/// A browser's push subscription, as `PushSubscription.toJSON()` gives it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct PushSubscribe {
    /// The push service's address for this browser (https).
    pub endpoint: String,
    pub keys: PushKeys,
}

/// The browser's keys for its subscription, base64url.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct PushKeys {
    /// Its P-256 public key (65 bytes).
    pub p256dh: String,
    /// Its authentication secret (16 bytes).
    pub auth: String,
}

/// `POST /api/v1/notify/push/unsubscribe`: the browser's subscription to forget.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct PushUnsubscribe {
    /// The push service's address for this browser, as its subscription gives it.
    pub endpoint: String,
}

/// `POST /api/v1/notify/push/test`: a test approval went to this many phones.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct PushTested {
    pub phones: u32,
}
