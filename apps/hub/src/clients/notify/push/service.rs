//! An ask by email too (launch L13; operator, 2026-12-12: an approval "queues up via the
//! dashboard and email" and the phone): [`Push::announce`] pushes to the person's phones and,
//! when the hub can send mail (`crate::clients::notify::mail`: Settings › Email, or the install's) and the person has an
//! address (their password's, or a linked sign-in's), mails them the same words with the link to
//! the ask's one page. Only asks are announced this way; the hub's other pushes stay pushes.
//! Mail, like push, is a hint: a failure is logged and the ask still waits on its page.

use std::sync::Arc;

use super::Push;
use crate::clients::notify::mail::{model::Purpose, service::Mail};
use crate::identity::accounts::Accounts;

/// What mailing an ask needs: the hub's mail server as it is now, the accounts (for each
/// person's address) and the hub's address (for the links).
#[derive(Clone)]
pub struct Mailing {
    mail: Arc<Mail>,
    accounts: Arc<Accounts>,
    public_url: String,
}

impl Mailing {
    /// The sign-in's mail server and accounts, linking to the hub at its configured address.
    pub fn of(hub: &crate::identity::web::passkeys::HubSignIn) -> Self {
        Self {
            mail: hub.mail().clone(),
            accounts: hub.accounts().clone(),
            public_url: hub.public_url().trim_end_matches('/').to_string(),
        }
    }
}

/// The email for an ask: its title as the subject, its words, and the link to its page.
pub(crate) fn letter(public_url: &str, payload: &serde_json::Value) -> (String, String) {
    let title = payload["title"]
        .as_str()
        .unwrap_or("Something waits for you");
    let words = payload["body"].as_str().unwrap_or_default();
    let page = payload["url"].as_str().unwrap_or("/asks");
    let link = if page.starts_with("http") {
        page.to_string()
    } else {
        format!("{public_url}{page}")
    };
    let body = format!(
        "{words}\n\nAnswer it once, here or on your phone:\n{link}\n\nEverything that waits for you: {public_url}/asks\n"
    );
    (title.to_string(), body)
}

impl Push {
    /// Mail what [`Push::announce`] pushes, too.
    pub fn mailing(self, mailing: Option<Mailing>) -> Self {
        if let Some(mailing) = mailing {
            let _ = self.mailing.set(mailing);
        }
        self
    }

    /// An ask for `subjects`: pushed to their phones, and mailed to each one's address when the
    /// hub can send mail. In the background; outcomes are logged, never raised.
    pub fn announce(self: &Arc<Self>, subjects: Vec<String>, payload: serde_json::Value) {
        let push = self.clone();
        tokio::spawn(async move {
            push.notify(&subjects, &payload).await;
            let Some(mailing) = push.mailing.get() else {
                return;
            };
            if !mailing.mail.available() {
                return;
            }
            let (subject, body) = letter(&mailing.public_url, &payload);
            for person in &subjects {
                match mailing.accounts.address_of(person).await {
                    Ok(Some(to)) => {
                        if let Err(why) =
                            mailing.mail.send(Purpose::Ask, &to, &subject, &body).await
                        {
                            tracing::warn!(target: "hub", "an ask's email was not sent: {why}");
                        }
                    }
                    Ok(None) => {}
                    Err(error) => {
                        tracing::error!(target: "hub", "an ask's email: {}", error.message)
                    }
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::letter;

    #[test]
    fn an_asks_email_has_its_words_and_the_link_to_its_page() {
        let (subject, body) = letter(
            "https://hub.example",
            &serde_json::json!({ "title": "Root step waiting", "body": "Claude asks to run a command as root on dabo", "url": "/machines/root-steps/rs_1" }),
        );
        assert_eq!(subject, "Root step waiting");
        assert!(
            body.starts_with("Claude asks to run a command as root on dabo\n"),
            "{body}"
        );
        assert!(
            body.contains("https://hub.example/machines/root-steps/rs_1\n"),
            "{body}"
        );
        assert!(body.contains("https://hub.example/asks"), "{body}");
        let (_, absolute) = letter(
            "https://hub.example",
            &serde_json::json!({ "url": "https://hub.example/input?request=r1" }),
        );
        assert!(
            absolute.contains("\nhttps://hub.example/input?request=r1\n"),
            "{absolute}"
        );
    }
}
