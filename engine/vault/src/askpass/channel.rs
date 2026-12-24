//! The one-time channel between [`super::run`] and the helper ssh starts: a listener on 127.0.0.1
//! that answers a caller who brings its 256-bit token and a password prompt, as many times as it
//! was opened for (once), then refuses; it stops when it is dropped, with ssh. Every read and
//! write has a deadline, and what a caller sends is bounded.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use zeroize::Zeroizing;

use super::password_prompt;

/// How long a caller has to ask, and the helper to hear back.
pub const DEADLINE: Duration = Duration::from_secs(10);
/// The most a caller sends: its token and a prompt.
const MAX_ASK: usize = 4096;
/// The most an answer holds: `ok\n` and the value.
const MAX_ANSWER: usize = crate::source::MAX_VALUE_BYTES + 16;

/// The channel, serving while it lives.
pub struct Channel {
    address: String,
    stop: Arc<AtomicBool>,
    answered: Arc<AtomicUsize>,
    server: Option<std::thread::JoinHandle<()>>,
}

impl std::fmt::Debug for Channel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Channel")
    }
}

fn token() -> std::io::Result<Zeroizing<String>> {
    let mut bytes = Zeroizing::new([0u8; 32]);
    getrandom::fill(bytes.as_mut()).map_err(std::io::Error::other)?;
    Ok(Zeroizing::new(
        bytes.iter().map(|b| format!("{b:02x}")).collect(),
    ))
}

/// Whether `a` and `b` are equal, in a time that does not say where they differ.
fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

impl Channel {
    /// Listen on 127.0.0.1, answering `value` to up to `answers` password prompts.
    pub fn open(value: Zeroizing<String>, answers: usize) -> std::io::Result<Channel> {
        let listener = TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], 0)))?;
        listener.set_nonblocking(true)?;
        let port = listener.local_addr()?.port();
        let token = token()?;
        let address = format!("127.0.0.1:{port}/{}", token.as_str());
        let stop = Arc::new(AtomicBool::new(false));
        let answered = Arc::new(AtomicUsize::new(0));
        let server = {
            let (stop, answered) = (stop.clone(), answered.clone());
            std::thread::spawn(move || {
                while !stop.load(Ordering::SeqCst) {
                    match listener.accept() {
                        Ok((stream, _)) => {
                            let _ = serve(stream, &token, &value, answers, &answered);
                        }
                        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                            std::thread::sleep(Duration::from_millis(20));
                        }
                        Err(_) => std::thread::sleep(Duration::from_millis(20)),
                    }
                }
            })
        };
        Ok(Channel {
            address,
            stop,
            answered,
            server: Some(server),
        })
    }

    /// What [`super::ENV`] holds: the port and the token, never the value.
    pub fn address(&self) -> &str {
        &self.address
    }

    /// How many prompts it answered.
    pub fn answered(&self) -> usize {
        self.answered.load(Ordering::SeqCst)
    }
}

impl Drop for Channel {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(server) = self.server.take() {
            let _ = server.join();
        }
    }
}

/// One caller: its token and prompt read, then the value or a refusal written.
fn serve(
    mut stream: TcpStream,
    token: &str,
    value: &str,
    answers: usize,
    answered: &AtomicUsize,
) -> std::io::Result<()> {
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(Some(DEADLINE))?;
    stream.set_write_timeout(Some(DEADLINE))?;
    let mut asked = Vec::new();
    (&mut stream).take(MAX_ASK as u64).read_to_end(&mut asked)?;
    let asked = String::from_utf8_lossy(&asked);
    let (given, prompt) = asked.split_once('\n').unwrap_or((&asked, ""));
    let refusal = if !same(given.trim().as_bytes(), token.as_bytes()) {
        Some("this channel does not know that token")
    } else if !password_prompt(prompt) {
        Some(
            "ssh asked for something other than the password (a key's passphrase, a question): nothing is answered",
        )
    } else if answered.fetch_add(1, Ordering::SeqCst) >= answers {
        Some("the one answer this sign-in had is spent: the password was refused once already")
    } else {
        None
    };
    match refusal {
        None => {
            let mut answer = Zeroizing::new(b"ok\n".to_vec());
            answer.extend_from_slice(value.as_bytes());
            stream.write_all(&answer)?;
        }
        Some(why) => stream.write_all(format!("no\n{why}").as_bytes())?,
    }
    stream.flush()
}

/// The helper's side: ask the channel at `address` ([`super::ENV`]) for the answer to `prompt`.
pub fn ask(address: &str, prompt: &str) -> Result<Zeroizing<String>, String> {
    let (at, token) = address
        .split_once('/')
        .ok_or_else(|| format!("{} does not name a channel", super::ENV))?;
    let at: SocketAddr = at
        .parse()
        .map_err(|_| format!("{} does not name a channel", super::ENV))?;
    if !at.ip().is_loopback() {
        return Err("the channel is only ever on this computer".to_string());
    }
    if !password_prompt(prompt) {
        return Err(
            "ssh asked for something other than the password: nothing is answered".to_string(),
        );
    }
    let mut stream = TcpStream::connect_timeout(&at, DEADLINE)
        .map_err(|error| format!("the channel does not answer: {error}"))?;
    stream
        .set_read_timeout(Some(DEADLINE))
        .and_then(|()| stream.set_write_timeout(Some(DEADLINE)))
        .map_err(|error| error.to_string())?;
    let line: String = prompt
        .chars()
        .filter(|c| !c.is_control())
        .take(1024)
        .collect();
    stream
        .write_all(format!("{token}\n{line}").as_bytes())
        .and_then(|()| stream.shutdown(std::net::Shutdown::Write))
        .map_err(|error| format!("the channel does not answer: {error}"))?;
    let mut answer = Zeroizing::new(Vec::new());
    stream
        .take(MAX_ANSWER as u64)
        .read_to_end(&mut answer)
        .map_err(|error| format!("the channel does not answer: {error}"))?;
    if let Some(value) = answer.strip_prefix(b"ok\n") {
        return std::str::from_utf8(value)
            .map(|v| Zeroizing::new(v.to_string()))
            .map_err(|_| "the channel answered something that is not text".to_string());
    }
    match answer.strip_prefix(b"no\n") {
        Some(why) => Err(String::from_utf8_lossy(why).into_owned()),
        None => Err("the channel answered nothing".to_string()),
    }
}
