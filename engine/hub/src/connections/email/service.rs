//! An email through a Resend connection: the email checked and shaped, the connection chosen,
//! and the call made through `Connections::call`, so the key, the host and the answer are held
//! exactly as for any other call.

use devagotchi_contracts::BridgeError;
use serde_json::Value;

use super::model::{EmailSendIn, EmailSent, MAX_RECIPIENTS};
use crate::connections::{CallIn, Connections, model::ADD_PATH, refuse};

impl Connections {
    /// One email through the tenant's Resend connection: the one named, else its only one.
    /// The same call as `call` (`POST /emails`), shaped and checked first, and Resend's id
    /// back; a refusal from Resend is `email_refused` with what Resend said.
    pub async fn send_email(
        &self,
        tenant: &str,
        input: &EmailSendIn,
    ) -> Result<EmailSent, BridgeError> {
        let one_line = |text: &str, most: usize| {
            !text.trim().is_empty() && text.len() <= most && !text.chars().any(char::is_control)
        };
        if !one_line(&input.from, 320) || !input.from.contains('@') {
            return Err(refuse("invalid", "from is one address, or Name <address>"));
        }
        if input.to.is_empty()
            || input.to.len() > MAX_RECIPIENTS
            || !input
                .to
                .iter()
                .all(|to| one_line(to, 320) && to.contains('@'))
        {
            return Err(refuse(
                "invalid",
                format!("to is 1 to {MAX_RECIPIENTS} addresses"),
            ));
        }
        if !one_line(&input.subject, 998) {
            return Err(refuse("invalid", "subject is one line"));
        }
        if input.text.trim().is_empty() && input.html.trim().is_empty() {
            return Err(refuse("invalid", "give text, html, or both"));
        }
        let name = self.resend_connection(tenant, &input.connection).await?;
        let mut body = serde_json::json!({
            "from": input.from.trim(),
            "to": input.to.iter().map(|to| to.trim()).collect::<Vec<_>>(),
            "subject": input.subject,
        });
        for (field, value) in [("text", &input.text), ("html", &input.html)] {
            if !value.trim().is_empty() {
                body[field] = Value::String(value.clone());
            }
        }
        let sent = CallIn {
            connection: name.clone(),
            method: "POST".into(),
            path: "/emails".into(),
            query: Default::default(),
            body: Some(body),
        };
        let answer = self.call(tenant, &sent).await?;
        if !(200..300).contains(&answer.status) {
            let said = answer
                .body
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("it gave no reason");
            return Err(refuse(
                "email_refused",
                format!("Resend refused the email ({}): {said}", answer.status),
            ));
        }
        let id = answer
            .body
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| refuse("email_refused", "Resend answered without an email id"))?;
        Ok(EmailSent {
            connection: name,
            id: id.to_string(),
        })
    }

    /// The Resend connection an email goes through: `named`, which must be one, else the
    /// tenant's only one.
    async fn resend_connection(&self, tenant: &str, named: &str) -> Result<String, BridgeError> {
        let all = self.accounts().connections(tenant).await?;
        let resend: Vec<&str> = all
            .iter()
            .filter(|c| c.service == "resend")
            .map(|c| c.name.as_str())
            .collect();
        match (named.trim(), resend.as_slice()) {
            ("", []) => Err(refuse(
                "not_connected",
                format!(
                    "this account connected no Resend: a person adds one on {ADD_PATH}, with a Resend key"
                ),
            )),
            ("", [one]) => Ok(one.to_string()),
            ("", many) => Err(refuse(
                "invalid",
                format!(
                    "this account has {} Resend connections: name one in connection ({})",
                    many.len(),
                    many.join(", ")
                ),
            )),
            (name, _) if resend.contains(&name) => Ok(name.to_string()),
            (name, _) if all.iter().any(|c| c.name == name) => Err(refuse(
                "invalid",
                format!("{name:?} is not a Resend connection"),
            )),
            (name, _) => Err(refuse(
                "not_found",
                format!("no connection {name:?}: connections lists them"),
            )),
        }
    }
}
