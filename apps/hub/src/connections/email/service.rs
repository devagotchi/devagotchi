//! An email through a Resend connection: the email checked, the connection chosen, its key opened
//! (sealed here, or read from Vaultix) and the email sent by the hub's one mail domain, through
//! the same Resend adapter the service's own mail uses (`crate::clients::notify::mail`), with the
//! customer's key: the call goes to Resend's origin only, and its refusal comes back in Resend's
//! words, scrubbed of the key and of every recipient.

use std::collections::BTreeMap;

use devagotchi_contracts::BridgeError;
use devagotchi_providers::Kind;

use super::model::{EmailSendIn, EmailSent, MAX_RECIPIENTS};
use crate::clients::notify::mail::model::{Failure, Outgoing, Sender};
use crate::connections::{Connections, model::ADD_PATH, refuse};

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
        let sender = Sender::parse(&input.from)
            .map_err(|_| refuse("invalid", "from is one address, or Name <address>"))?;
        let to: Vec<String> = input.to.iter().map(|to| to.trim().to_string()).collect();
        let html = Some(input.html.as_str()).filter(|html| !html.trim().is_empty());
        let message = Outgoing::new(&sender, &to, &input.subject, &input.text, html)
            .map_err(|error| refuse("invalid", error.message))?;
        let name = self.resend_connection(tenant, &input.connection).await?;
        let (_, key) = self.secret_for(tenant, &name).await?;
        let provider =
            devagotchi_providers::find(Kind::Email, crate::clients::notify::mail::resend::ID)
                .ok_or_else(|| refuse("invalid", "Resend is not in the email catalog"))?;
        let credentials = BTreeMap::from([("api_key".to_string(), key)]);
        let sent = crate::clients::notify::mail::service::send_through(
            provider,
            &credentials,
            self.mail_base().as_deref(),
            &message,
        )
        .await
        .map_err(|error| match error.failure {
            Failure::Invalid => refuse("invalid", error.message),
            _ => refuse("email_refused", message.unnamed(&error.message)),
        })?;
        Ok(EmailSent {
            connection: name,
            id: sent
                .id
                .ok_or_else(|| refuse("email_refused", "Resend answered without an email id"))?,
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
