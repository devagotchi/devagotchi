//! Cloud Admin's editor, besides the items themselves: an item drawn as its page would be, with
//! every problem at its field (`content_preview`), and a how-to's video, made from its steps: the
//! hub gives a how-to's steps as the site's video
//! composition takes them (`apps/turnkey-video`, its `HowTo` composition, through
//! `render-how-to.sh`), on a computer of the operator's and never on the server or in CI; the video
//! that comes out is attached back to the how-to as its YouTube id or a file of the site's.
//!
//! # Owns
//!
//! No tables: the draft, the preview and the props' shapes (`model`).
//!
//! # Serves
//!
//! `content_preview` and `content_video_props` (`http`), for Cloud Admin › Content: the form's
//! Preview and Check, and a how-to's "Download the steps".
//!
//! # Settings
//!
//! None.
//!
//! # Depends on
//!
//! `content` for the items, the check and who may read them; `content::web` for how a page draws;
//! `site` for the product's name.

pub mod http;
pub mod model;
