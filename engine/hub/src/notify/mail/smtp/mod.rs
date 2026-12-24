//! Mail over SMTP submission (RFC 6409), through lettre: the one way the hub speaks to a mail
//! server, for the catalog's SMTP entries (a mailbox provider's preset, or a custom server) and
//! the install's own server (`auth.email`). lettre writes the message (its headers, MIME, a `Date`
//! and a `Message-ID`, every non-ASCII header and body encoded) and speaks the protocol on the
//! hub's own rustls with the platform's verifier; nothing here is TLS of our own.
//!
//! - STARTTLS on 587 is required, never skipped: a server that does not offer it is refused.
//!   Implicit TLS on 465 (RFC 8314) from the first byte. No TLS only to this machine's loopback.
//! - A server whose certificate the platform does not trust (a local bridge's, a private CA's)
//!   is reached only when the operator gives that certificate: it alone is trusted, for it alone.
//! - AUTH PLAIN, else LOGIN, whichever the server offers, only when a username is given.
//! - Every step has the deadline (`DEADLINE`), and a refusal is said as what it is: the login
//!   refused, TLS failed, relay denied, the mailbox or the sender refused, limited, unreachable.
//!   The server's words go with it, never the password.
//!
//! # Owns
//!
//! Nothing.
//!
//! # Serves
//!
//! [`Server`], [`open`] and the adapter it opens, to `super::service`.
//!
//! # Settings
//!
//! None: the server and its login are the caller's.
//!
//! # Depends on
//!
//! `lettre` (the message and the protocol), `devagotchi-providers` (an SMTP entry's templates).

use lettre::message::{Mailbox, Message, MultiPart, SinglePart};
use lettre::transport::smtp::authentication::{Credentials, Mechanism};
use lettre::transport::smtp::client::{
    AsyncSmtpConnection, Certificate, CertificateStore, TlsParameters, TlsParametersBuilder,
};
use lettre::transport::smtp::commands::{Data, Mail, Rcpt};
use lettre::transport::smtp::extension::ClientId;

pub mod model;

use model::describe;
pub use model::{Server, certificate_of};

use devagotchi_providers::Tls;

use super::model::{Adapter, DEADLINE, Failure, MailError, Outgoing, Pending, Sender, Sent};

fn invalid(message: impl Into<String>) -> MailError {
    MailError::new(Failure::Invalid, message)
}

/// A mail server as an adapter.
struct Smtp {
    server: Server,
}

/// `server` as the way mail is sent.
pub fn open(server: Server) -> Box<dyn Adapter> {
    Box::new(Smtp { server })
}

/// The words a server sent with an error, when it sent any.
fn said(error: &lettre::transport::smtp::Error) -> String {
    std::error::Error::source(error)
        .map(|source| source.to_string())
        .unwrap_or_default()
        .chars()
        .filter(|c| !c.is_control())
        .take(300)
        .collect()
}

/// What a step of the conversation was, for the words around its refusal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Connect,
    Tls,
    Login,
    Sender,
    Recipient,
    Message,
}

fn late(server: &Server) -> MailError {
    MailError::new(
        Failure::TimedOut,
        format!(
            "The mail server at {}:{} did not answer in time.",
            server.host, server.port
        ),
    )
}

/// A refusal at `step` as what it is, with the server's code and words.
fn refused(server: &Server, step: Step, error: &lettre::transport::smtp::Error) -> MailError {
    let at = format!("{}:{}", server.host, server.port);
    let words = said(error);
    let code = error.status().map(|code| code.to_string());
    let with = match (&code, words.is_empty()) {
        (Some(code), false) => format!(" ({code} {words})"),
        (Some(code), true) => format!(" ({code})"),
        (None, false) => format!(" ({words})"),
        (None, true) => String::new(),
    };
    let lower = words.to_ascii_lowercase();
    if error.is_timeout() {
        return late(server);
    }
    if error.is_tls() || step == Step::Tls {
        return MailError::new(
            Failure::TlsFailed,
            format!(
                "TLS with the mail server at {at} failed{with}: check the port and its security (587 is STARTTLS, 465 is TLS), and that its certificate names {}.",
                server.host
            ),
        );
    }
    let limited = code.as_deref() == Some("421")
        || ["rate", "limit", "too many", "throttl"]
            .iter()
            .any(|hint| lower.contains(hint));
    if error.is_transient() && limited {
        return MailError::new(
            Failure::RateLimited,
            format!(
                "The mail server at {at} is limiting what it takes{with}. Try again in a while."
            ),
        );
    }
    let failure = match step {
        Step::Connect if code.is_none() => Failure::Unreachable,
        Step::Connect | Step::Message => Failure::Rejected,
        Step::Tls => Failure::TlsFailed,
        Step::Login => Failure::AuthRefused,
        Step::Sender => Failure::SenderRefused,
        Step::Recipient if lower.contains("relay") || lower.starts_with("5.7.1") => {
            Failure::RelayDenied
        }
        Step::Recipient => Failure::MailboxRefused,
    };
    let message = match failure {
        Failure::Unreachable => format!("The mail server at {at} could not be reached{with}."),
        Failure::AuthRefused => format!(
            "The mail server at {at} refused the login{with}: check the username and password (many providers take only an app password)."
        ),
        Failure::SenderRefused => format!(
            "The mail server at {at} refused the address mail is sent as{with}: send as an address this login may use."
        ),
        Failure::RelayDenied => format!(
            "The mail server at {at} will not pass mail on for this login{with}: it relays only for a signed-in account, or only to its own domains."
        ),
        Failure::MailboxRefused => format!("The recipient's mail server refused it{with}."),
        _ => format!("The mail server at {at} refused the message{with}."),
    };
    MailError::new(failure, message)
}

impl Smtp {
    fn tls(&self) -> Result<TlsParameters, MailError> {
        let mut builder = TlsParametersBuilder::new(self.server.host.clone());
        if let Some(der) = &self.server.trusted {
            let root = Certificate::from_der(der.clone()).map_err(|error| {
                MailError::new(
                    Failure::TlsFailed,
                    format!("The certificate given for the mail server does not read: {error}."),
                )
            })?;
            builder = builder
                .certificate_store(CertificateStore::None)
                .add_root_certificate(root);
        }
        builder
            .build_rustls()
            .map_err(|error| refused(&self.server, Step::Tls, &error))
    }

    /// A connection with the greeting read, TLS up (always, unless to loopback without it) and the
    /// user signed in: ready for MAIL FROM. `me` is the name the hub greets the server with.
    async fn open(&self, me: &str) -> Result<AsyncSmtpConnection, MailError> {
        let server = &self.server;
        let hello = ClientId::Domain(me.to_string());
        let implicit = match server.tls {
            Tls::Implicit => Some(self.tls()?),
            Tls::Starttls | Tls::None => None,
        };
        let mut connection = AsyncSmtpConnection::connect_tokio1(
            (server.host.as_str(), server.port),
            Some(DEADLINE),
            &hello,
            implicit,
            None,
        )
        .await
        .map_err(|error| {
            // TLS from the first byte: once connected, what fails is the handshake (lettre names
            // a refused one a connection error, with rustls's words).
            let words = said(&error).to_ascii_lowercase();
            let handshake = server.tls == Tls::Implicit
                && [
                    "corrupt message",
                    "certificate",
                    "handshake",
                    "invalidcontenttype",
                    "alert",
                    "tls",
                ]
                .iter()
                .any(|word| words.contains(word));
            let step = if error.is_tls() || handshake {
                Step::Tls
            } else {
                Step::Connect
            };
            refused(server, step, &error)
        })?;
        if server.tls == Tls::Starttls {
            if !connection.can_starttls() {
                return Err(MailError::new(
                    Failure::TlsFailed,
                    format!(
                        "The mail server at {}:{} does not offer STARTTLS, so nothing was sent: choose TLS on port 465 if it offers that.",
                        server.host, server.port
                    ),
                ));
            }
            connection
                .starttls(self.tls()?, &hello)
                .await
                .map_err(|error| refused(server, Step::Tls, &error))?;
        }
        if let Some(user) = &server.username {
            let password = server.password.clone().ok_or_else(|| {
                MailError::new(
                    Failure::AuthRefused,
                    "The mail server's login has no password set.",
                )
            })?;
            let credentials = Credentials::new(user.clone(), password);
            connection
                .auth(&[Mechanism::Plain, Mechanism::Login], &credentials)
                .await
                .map_err(|error| {
                    if error.status().is_none() && error.is_client() {
                        MailError::new(
                            Failure::AuthRefused,
                            format!(
                                "The mail server at {}:{} offers no login the hub speaks (AUTH PLAIN or LOGIN).",
                                server.host, server.port
                            ),
                        )
                    } else {
                        refused(server, Step::Login, &error)
                    }
                })?;
        }
        Ok(connection)
    }

    async fn deliver(&self, message: &Outgoing) -> Result<Sent, MailError> {
        let (email, id) = written(message)?;
        let envelope = email.envelope().clone();
        let bytes = email.formatted();
        let mut connection = self.open(message.from.domain()).await?;
        connection
            .command(Mail::new(envelope.from().cloned(), Vec::new()))
            .await
            .map_err(|error| refused(&self.server, Step::Sender, &error))?;
        for to in envelope.to() {
            connection
                .command(Rcpt::new(to.clone(), Vec::new()))
                .await
                .map_err(|error| {
                    let mut refusal = refused(&self.server, Step::Recipient, &error);
                    refusal.message = message.unnamed(&refusal.message);
                    refusal
                })?;
        }
        connection
            .command(Data)
            .await
            .map_err(|error| refused(&self.server, Step::Message, &error))?;
        connection
            .message(&bytes)
            .await
            .map_err(|error| refused(&self.server, Step::Message, &error))?;
        let _ = connection.quit().await;
        Ok(Sent { id: Some(id) })
    }
}

/// The message as lettre writes it, and its `Message-ID`.
fn written(message: &Outgoing) -> Result<(Message, String), MailError> {
    let parse = |address: &str| {
        address
            .parse::<lettre::Address>()
            .map_err(|_| invalid(format!("{address} is not an address a mail server takes.")))
    };
    let from = Mailbox::new(message.from.name.clone(), parse(&message.from.address)?);
    let id = format!(
        "<{}@{}>",
        hex::encode(crate::machines::random::<16>()),
        message.from.domain()
    );
    let mut builder = Message::builder().from(from);
    for to in &message.to {
        builder = builder.to(Mailbox::new(None, parse(to)?));
    }
    let mut builder = builder
        .subject(message.subject.clone())
        .message_id(Some(id.clone()))
        .date_now();
    if let Some(reply) = &message.reply_to {
        builder = builder.reply_to(Mailbox::new(None, parse(reply)?));
    }
    let email = match &message.html {
        None => builder.singlepart(SinglePart::plain(message.text.clone())),
        Some(html) => builder.multipart(MultiPart::alternative_plain_html(
            message.text.clone(),
            html.clone(),
        )),
    }
    .map_err(|error| invalid(format!("The message could not be written: {error}.")))?;
    Ok((email, id))
}

impl Adapter for Smtp {
    fn send<'a>(&'a self, message: &'a Outgoing) -> Pending<'a, Sent> {
        Box::pin(async move {
            tokio::time::timeout(DEADLINE, self.deliver(message))
                .await
                .unwrap_or_else(|_| Err(late(&self.server)))
        })
    }

    fn check<'a>(&'a self, from: &'a Sender) -> Pending<'a, ()> {
        Box::pin(async move {
            let checked = async {
                let mut connection = self.open(from.domain()).await?;
                let _ = connection.quit().await;
                Ok(())
            };
            tokio::time::timeout(DEADLINE, checked)
                .await
                .unwrap_or_else(|_| Err(late(&self.server)))
        })
    }

    fn describe(&self) -> String {
        describe(&self.server)
    }
}
