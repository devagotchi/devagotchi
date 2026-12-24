//! A mail server for tests, on loopback: plain SMTP (the install's `?tls=none`), STARTTLS or TLS
//! from the first byte with a certificate made for this run (trusted only by a client given it),
//! AUTH PLAIN and LOGIN, and a refusal at any step a test names, each with the reply code and
//! words a mail server sends (RFC 5321 §4.2, RFC 3463, RFC 4954). Every message is kept: its
//! envelope, the login it came with, its raw text and its text decoded (quoted-printable and
//! base64 bodies, as a mail program reads them).

use std::sync::{Arc, Mutex};

use base64::{Engine, engine::general_purpose::STANDARD};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpListener;

/// One message as the stand-in received it.
#[derive(Debug, Clone, Default)]
pub struct Received {
    pub from: String,
    pub to: String,
    /// Its headers and its body decoded, as a mail program shows it.
    pub data: String,
    /// What came after DATA, as sent.
    pub raw: String,
    /// The AUTH line's argument: `PLAIN <base64>`'s base64, or `LOGIN`'s user and password.
    pub auth: Option<String>,
}

/// How the stand-in secures its connections.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Security {
    Plain,
    /// Offers STARTTLS.
    StartTls,
    /// Plain, and offers no STARTTLS.
    NoStartTls,
    /// TLS from the first byte.
    Implicit,
}

/// Where it refuses, as a test asks.
#[derive(Debug, Clone, Default)]
pub struct Refusals {
    pub login: bool,
    pub sender: bool,
    pub relay: bool,
    pub mailbox: bool,
    pub limited: bool,
    /// The AUTH mechanisms it offers; empty: `PLAIN LOGIN`.
    pub mechanisms: &'static str,
    /// The one login it takes, when it checks one.
    pub password: Option<String>,
}

pub struct Stub {
    /// `smtp://user@127.0.0.1:port?tls=none` for a plain one, or the host and port.
    pub url: String,
    pub port: u16,
    pub received: Arc<Mutex<Vec<Received>>>,
    /// The certificate (DER) a TLS stand-in serves, for the client that trusts it.
    pub certificate: Option<Vec<u8>>,
}

/// A plain stand-in, any login taken: what most tests send through.
pub async fn start(user: &str) -> Stub {
    started(user, Security::Plain, Refusals::default()).await
}

trait Io: AsyncRead + AsyncWrite + Unpin + Send {}
impl<T: AsyncRead + AsyncWrite + Unpin + Send> Io for T {}

fn acceptor() -> (tokio_rustls::TlsAcceptor, Vec<u8>) {
    let made = rcgen::generate_simple_self_signed(vec!["127.0.0.1".into(), "localhost".into()])
        .expect("a test certificate");
    let der = made.cert.der().to_vec();
    let key = rustls::pki_types::PrivateKeyDer::Pkcs8(made.signing_key.serialize_der().into());
    let config = rustls::ServerConfig::builder_with_provider(Arc::new(
        rustls::crypto::aws_lc_rs::default_provider(),
    ))
    .with_safe_default_protocol_versions()
    .unwrap()
    .with_no_client_auth()
    .with_single_cert(vec![der.clone().into()], key)
    .unwrap();
    (tokio_rustls::TlsAcceptor::from(Arc::new(config)), der)
}

/// A stand-in secured as `security`, refusing as `refusals` says.
pub async fn started(user: &str, security: Security, refusals: Refusals) -> Stub {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let url = match security {
        Security::Plain => format!("smtp://{user}@127.0.0.1:{port}?tls=none"),
        _ => format!("127.0.0.1:{port}"),
    };
    let tls = matches!(security, Security::StartTls | Security::Implicit).then(acceptor);
    let certificate = tls.as_ref().map(|(_, der)| der.clone());
    let acceptor = tls.map(|(acceptor, _)| acceptor);
    let received = Arc::new(Mutex::new(Vec::new()));
    let kept = received.clone();
    tokio::spawn(async move {
        loop {
            let Ok((socket, _)) = listener.accept().await else {
                return;
            };
            let (kept, refusals, acceptor) = (kept.clone(), refusals.clone(), acceptor.clone());
            tokio::spawn(async move {
                let stream: Box<dyn Io> = match (security, &acceptor) {
                    (Security::Implicit, Some(acceptor)) => match acceptor.accept(socket).await {
                        Ok(tls) => Box::new(tls),
                        Err(_) => return,
                    },
                    _ => Box::new(socket),
                };
                talk(stream, security, refusals, kept, acceptor).await;
            });
        }
    });
    Stub {
        url,
        port,
        received,
        certificate,
    }
}

async fn read_line(stream: &mut Box<dyn Io>) -> Option<String> {
    let mut bytes = Vec::new();
    loop {
        let mut one = [0u8; 1];
        match stream.read(&mut one).await {
            Ok(0) | Err(_) => return None,
            Ok(_) => {}
        }
        if one[0] == b'\n' {
            let text = String::from_utf8_lossy(&bytes)
                .trim_end_matches('\r')
                .to_string();
            return Some(text);
        }
        bytes.push(one[0]);
    }
}

async fn say(stream: &mut Box<dyn Io>, text: &str) {
    let _ = stream.write_all(text.as_bytes()).await;
    let _ = stream.flush().await;
}

/// The conversation, on a plain stream until STARTTLS hands it to TLS.
async fn talk(
    mut stream: Box<dyn Io>,
    security: Security,
    refusals: Refusals,
    kept: Arc<Mutex<Vec<Received>>>,
    acceptor: Option<tokio_rustls::TlsAcceptor>,
) {
    let mut secured = security == Security::Implicit;
    let mut message = Received::default();
    say(&mut stream, "220 stand-in ESMTP\r\n").await;
    while let Some(line) = read_line(&mut stream).await {
        let upper = line.to_ascii_uppercase();
        if upper.starts_with("EHLO") {
            let mechanisms = if refusals.mechanisms.is_empty() {
                "PLAIN LOGIN"
            } else {
                refusals.mechanisms
            };
            let starttls = security == Security::StartTls && !secured;
            say(
                &mut stream,
                &format!(
                    "250-stand-in\r\n{}250-8BITMIME\r\n250 AUTH {mechanisms}\r\n",
                    if starttls { "250-STARTTLS\r\n" } else { "" }
                ),
            )
            .await;
        } else if upper == "STARTTLS" && security == Security::StartTls && !secured {
            say(&mut stream, "220 2.0.0 ready to start TLS\r\n").await;
            // The plain stream is a TcpStream boxed: TLS is set up over it as a new box.
            let Some(acceptor) = &acceptor else { return };
            match acceptor.accept(stream).await {
                Ok(tls) => {
                    stream = Box::new(tls);
                    secured = true;
                }
                Err(_) => return,
            }
        } else if upper.starts_with("AUTH PLAIN") {
            let token = line.get(11..).unwrap_or_default().to_string();
            let decoded = STANDARD.decode(&token).unwrap_or_default();
            let password = String::from_utf8_lossy(&decoded)
                .rsplit('\0')
                .next()
                .unwrap_or_default()
                .to_string();
            message.auth = Some(token);
            let taken = !refusals.login
                && refusals
                    .password
                    .as_deref()
                    .is_none_or(|want| want == password);
            say(
                &mut stream,
                if taken {
                    "235 2.7.0 Authentication successful\r\n"
                } else {
                    "535 5.7.8 Authentication credentials invalid\r\n"
                },
            )
            .await;
        } else if upper.starts_with("AUTH LOGIN") {
            say(&mut stream, "334 VXNlcm5hbWU6\r\n").await;
            let user = line_or_empty(&mut stream).await;
            say(&mut stream, "334 UGFzc3dvcmQ6\r\n").await;
            let password = line_or_empty(&mut stream).await;
            let plain = |text: &str| {
                String::from_utf8_lossy(&STANDARD.decode(text).unwrap_or_default()).to_string()
            };
            message.auth = Some(format!("LOGIN {} {}", plain(&user), plain(&password)));
            let taken = !refusals.login
                && refusals
                    .password
                    .as_deref()
                    .is_none_or(|want| want == plain(&password));
            say(
                &mut stream,
                if taken {
                    "235 2.7.0 Authentication successful\r\n"
                } else {
                    "535 5.7.8 Authentication credentials invalid\r\n"
                },
            )
            .await;
        } else if upper.starts_with("MAIL FROM:") {
            message.from = line[10..].trim().trim_matches(['<', '>']).to_string();
            let answer = if refusals.limited {
                "421 4.7.0 Too many messages, rate limited: try again later\r\n"
            } else if refusals.sender {
                "553 5.7.1 Sender address rejected: not owned by user\r\n"
            } else {
                "250 2.1.0 Ok\r\n"
            };
            say(&mut stream, answer).await;
        } else if upper.starts_with("RCPT TO:") {
            message.to = line[8..].trim().trim_matches(['<', '>']).to_string();
            let answer = if refusals.relay {
                format!("554 5.7.1 <{}>: Relay access denied\r\n", message.to)
            } else if refusals.mailbox {
                format!(
                    "550 5.1.1 <{}>: Recipient address rejected: User unknown\r\n",
                    message.to
                )
            } else {
                "250 2.1.5 Ok\r\n".to_string()
            };
            say(&mut stream, &answer).await;
        } else if upper == "DATA" {
            say(&mut stream, "354 End data with <CR><LF>.<CR><LF>\r\n").await;
            let mut raw = String::new();
            while let Some(data) = read_line(&mut stream).await {
                if data == "." {
                    break;
                }
                // A line that starts with a dot came doubled (RFC 5321 §4.5.2).
                raw.push_str(
                    data.strip_prefix('.')
                        .filter(|_| data.starts_with(".."))
                        .unwrap_or(&data),
                );
                raw.push('\n');
            }
            message.data = decoded(&raw);
            message.raw = raw;
            kept.lock().unwrap().push(std::mem::take(&mut message));
            say(&mut stream, "250 2.0.0 Ok: queued as STANDIN1\r\n").await;
        } else if upper == "QUIT" {
            say(&mut stream, "221 2.0.0 Bye\r\n").await;
            return;
        } else if upper == "RSET" || upper == "NOOP" {
            say(&mut stream, "250 2.0.0 Ok\r\n").await;
        } else {
            say(&mut stream, "502 5.5.2 Command not recognized\r\n").await;
        }
    }
}

async fn line_or_empty(stream: &mut Box<dyn Io>) -> String {
    read_line(stream).await.unwrap_or_default()
}

/// A message's headers, then its body decoded by its `Content-Transfer-Encoding`, each part of a
/// multipart message in turn.
pub fn decoded(raw: &str) -> String {
    let (head, body) = raw.split_once("\n\n").unwrap_or((raw, ""));
    let lower = head.to_ascii_lowercase();
    if let Some(boundary) = lower.find("boundary=").map(|at| {
        head[at + 9..]
            .split(['\n', ';'])
            .next()
            .unwrap_or("")
            .trim_matches('"')
            .to_string()
    }) {
        let parts: Vec<String> = body
            .split(&format!("--{boundary}"))
            .filter(|part| !part.trim().is_empty() && !part.starts_with("--"))
            .map(|part| decoded(part.trim_start_matches('\n')))
            .collect();
        return format!("{head}\n\n{}", parts.join("\n"));
    }
    let text = if lower.contains("content-transfer-encoding: quoted-printable") {
        quoted_printable(body)
    } else if lower.contains("content-transfer-encoding: base64") {
        let joined: String = body.chars().filter(|c| !c.is_whitespace()).collect();
        String::from_utf8_lossy(&STANDARD.decode(joined).unwrap_or_default()).into_owned()
    } else {
        body.to_string()
    };
    format!("{head}\n\n{}", text.replace("\r\n", "\n"))
}

/// Quoted-printable (RFC 2045 §6.7): soft line breaks joined, `=XX` decoded.
fn quoted_printable(body: &str) -> String {
    let joined = body.replace("=\n", "");
    let mut bytes = Vec::new();
    let raw = joined.as_bytes();
    let mut at = 0;
    while at < raw.len() {
        if raw[at] == b'=' && at + 2 < raw.len() + 1 {
            if let Some(hex) = joined.get(at + 1..at + 3)
                && let Ok(byte) = u8::from_str_radix(hex, 16)
            {
                bytes.push(byte);
                at += 3;
                continue;
            }
        }
        bytes.push(raw[at]);
        at += 1;
    }
    String::from_utf8_lossy(&bytes).into_owned()
}
