//! Asking a recursive resolver: over UDP first, over TCP when the answer was truncated, each
//! server in turn until one answers, with a deadline on each try. It answers a name's TXT
//! strings, its addresses and its nameservers (the DNS domain's `domain` reads who answers a
//! domain's DNS from them).

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpStream, UdpSocket};

use super::model::{self, AAAA, Answer, Data, NOERROR, NS, NXDOMAIN, TXT};

/// The resolvers to ask (deploy-time): addresses, comma separated, each with a port or on 53.
pub const RESOLVERS_ENV: &str = "DEVAGOTCHI_HUB_RESOLVERS";
/// How long one try waits for its answer.
const DEADLINE: Duration = Duration::from_secs(3);

/// The recursive resolvers a lookup asks, in order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Resolver {
    servers: Vec<SocketAddr>,
}

/// `text` as a resolver's address: `1.1.1.1`, `1.1.1.1:5353`, `2606:4700::1111` or
/// `[2606:4700::1111]:53`.
fn server(text: &str) -> Option<SocketAddr> {
    let text = text.trim();
    text.parse::<SocketAddr>().ok().or_else(|| {
        text.parse::<IpAddr>()
            .ok()
            .map(|ip| SocketAddr::new(ip, 53))
    })
}

impl Resolver {
    #[cfg(test)]
    pub fn new(servers: Vec<SocketAddr>) -> Self {
        Self { servers }
    }

    /// `DEVAGOTCHI_HUB_RESOLVERS` when set, else the `nameserver` lines of `resolv_conf` (the
    /// system's, on Linux and in the image). An entry that is not an address stops the start.
    pub fn from_env(
        env: impl Fn(&str) -> Option<String>,
        resolv_conf: Option<&str>,
    ) -> Result<Self, String> {
        if let Some(list) = env(RESOLVERS_ENV).filter(|list| !list.trim().is_empty()) {
            let servers = list
                .split(',')
                .map(|entry| {
                    server(entry).ok_or_else(|| {
                        format!("{RESOLVERS_ENV}: {entry:?} is not a resolver's address (like 1.1.1.1 or 1.1.1.1:53)")
                    })
                })
                .collect::<Result<Vec<_>, _>>()?;
            return Ok(Self { servers });
        }
        let servers = resolv_conf
            .unwrap_or_default()
            .lines()
            .filter_map(|line| line.trim().strip_prefix("nameserver"))
            .filter_map(|rest| server(rest.split('%').next().unwrap_or(rest)))
            .collect();
        Ok(Self { servers })
    }

    /// The TXT strings at `name`: none when it has none or does not exist.
    pub async fn txt(&self, name: &str) -> Result<Vec<String>, String> {
        let answer = self.ask(name, TXT).await?;
        Ok(answer
            .records
            .into_iter()
            .filter_map(|record| match record.data {
                Data::Txt(text) => Some(text),
                _ => None,
            })
            .collect())
    }

    /// The nameservers `name` is delegated to, when it is a zone's apex (its NS records, in the
    /// order answered); none when it is not one or does not exist. A CNAME the resolver followed
    /// does not count: only NS records owned by `name` itself.
    pub async fn ns(&self, name: &str) -> Result<Vec<String>, String> {
        let owner = name.trim_end_matches('.').to_ascii_lowercase();
        let answer = self.ask(name, NS).await?;
        Ok(answer
            .records
            .into_iter()
            .filter(|record| record.name == owner)
            .filter_map(|record| match record.data {
                Data::Ns(server) => Some(server),
                _ => None,
            })
            .collect())
    }

    /// The IPv4 and IPv6 addresses `name` reaches, through any CNAME the resolver followed.
    pub async fn addresses(&self, name: &str) -> Result<(Vec<Ipv4Addr>, Vec<Ipv6Addr>), String> {
        let v4 = self.ask(name, model::A).await?;
        let v6 = self.ask(name, AAAA).await?;
        let four = v4
            .records
            .into_iter()
            .filter_map(|record| match record.data {
                Data::A(ip) => Some(ip),
                _ => None,
            })
            .collect();
        let six = v6
            .records
            .into_iter()
            .filter_map(|record| match record.data {
                Data::Aaaa(ip) => Some(ip),
                _ => None,
            })
            .collect();
        Ok((four, six))
    }

    /// The answer to `name`, type `kind`, from the first resolver that gives one: a name that
    /// does not exist answers with no records; a server that fails or refuses is passed over.
    pub async fn ask(&self, name: &str, kind: u16) -> Result<Answer, String> {
        if self.servers.is_empty() {
            return Err(format!(
                "this server has no DNS resolver to ask (set {RESOLVERS_ENV})"
            ));
        }
        let mut last = String::new();
        for server in &self.servers {
            match one(*server, name, kind).await {
                Ok(answer) if matches!(answer.rcode, NOERROR | NXDOMAIN) => {
                    return Ok(Answer {
                        records: if answer.rcode == NXDOMAIN {
                            Vec::new()
                        } else {
                            answer.records
                        },
                        ..answer
                    });
                }
                Ok(answer) => {
                    last = format!("the resolver answered with code {}", answer.rcode);
                }
                Err(why) => last = why,
            }
        }
        Err(format!("DNS could not be asked about {name}: {last}"))
    }
}

/// One question to one server: UDP, then TCP when the answer was truncated.
async fn one(server: SocketAddr, name: &str, kind: u16) -> Result<Answer, String> {
    let id = u16::from_be_bytes(crate::engine::system::random::<2>());
    let question = model::query(id, name, kind)?;
    let local: SocketAddr = match server {
        SocketAddr::V4(_) => (Ipv4Addr::UNSPECIFIED, 0).into(),
        SocketAddr::V6(_) => (Ipv6Addr::UNSPECIFIED, 0).into(),
    };
    let socket = UdpSocket::bind(local)
        .await
        .map_err(|error| format!("no socket to ask DNS: {error}"))?;
    socket
        .connect(server)
        .await
        .map_err(|error| format!("{server} could not be reached: {error}"))?;
    socket
        .send(&question)
        .await
        .map_err(|error| format!("{server} could not be asked: {error}"))?;
    let mut buffer = vec![0u8; usize::from(model::UDP_PAYLOAD) + 512];
    let answer = loop {
        let read = tokio::time::timeout(DEADLINE, socket.recv(&mut buffer))
            .await
            .map_err(|_| format!("{server} did not answer in time"))?
            .map_err(|error| format!("{server} did not answer: {error}"))?;
        // A stray datagram for another question is not this answer: wait on.
        match model::parse(id, &buffer[..read]) {
            Ok(answer) => break answer,
            Err(_) if buffer.get(..2) != Some(&id.to_be_bytes()[..]) => continue,
            Err(why) => return Err(why),
        }
    };
    if !answer.truncated {
        return Ok(answer);
    }
    tcp(server, id, &question).await
}

/// The question over TCP: each message after its two-byte length (RFC 1035 §4.2.2).
async fn tcp(server: SocketAddr, id: u16, question: &[u8]) -> Result<Answer, String> {
    let exchange = async {
        let mut stream = TcpStream::connect(server).await?;
        let mut framed = (question.len() as u16).to_be_bytes().to_vec();
        framed.extend_from_slice(question);
        stream.write_all(&framed).await?;
        let length = stream.read_u16().await?;
        let mut message = vec![0u8; usize::from(length)];
        stream.read_exact(&mut message).await?;
        Ok::<_, std::io::Error>(message)
    };
    let message = tokio::time::timeout(DEADLINE, exchange)
        .await
        .map_err(|_| format!("{server} did not answer over TCP in time"))?
        .map_err(|error| format!("{server} did not answer over TCP: {error}"))?;
    model::parse(id, &message)
}
