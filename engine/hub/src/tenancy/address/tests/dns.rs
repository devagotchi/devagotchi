//! A stand-in recursive resolver on loopback, answering from a table in DNS's wire format over
//! UDP and TCP, and the lookup against it: a TXT record, addresses, a name that does not exist,
//! an answer too large for UDP, a server that does not answer.

use std::collections::HashMap;
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, UdpSocket};

use super::super::lookup::model::{self, A, AAAA, Data, NS, TXT};
use super::super::lookup::service::Resolver;

type Table = Arc<Mutex<HashMap<(String, u16), Vec<Vec<u8>>>>>;

/// The stand-in resolver: what each name holds, by type.
#[derive(Clone)]
pub(crate) struct StandIn {
    pub(crate) addr: SocketAddr,
    table: Table,
    /// Answer over UDP truncated, with no records, so the lookup asks again over TCP.
    truncate: Arc<AtomicBool>,
}

impl StandIn {
    pub(crate) async fn start() -> Self {
        // A resolver answers on one port over UDP and TCP. A port free for UDP may be held over
        // TCP (the two are separate), so take a free UDP port and try TCP on it until both hold.
        let (udp, tcp, addr) = {
            let mut tries = 0;
            loop {
                let udp = UdpSocket::bind("127.0.0.1:0").await.unwrap();
                let addr = udp.local_addr().unwrap();
                match TcpListener::bind(addr).await {
                    Ok(tcp) => break (udp, tcp, addr),
                    Err(error) if error.kind() == std::io::ErrorKind::AddrInUse && tries < 50 => {
                        tries += 1
                    }
                    Err(error) => panic!("no port free over both UDP and TCP: {error}"),
                }
            }
        };
        let table: Table = Arc::default();
        let truncate = Arc::new(AtomicBool::new(false));
        let (answers, cut) = (table.clone(), truncate.clone());
        tokio::spawn(async move {
            let mut buffer = [0u8; 1500];
            loop {
                let Ok((read, from)) = udp.recv_from(&mut buffer).await else {
                    return;
                };
                let reply = reply(&buffer[..read], &answers, cut.load(Ordering::SeqCst));
                let _ = udp.send_to(&reply, from).await;
            }
        });
        let answers = table.clone();
        tokio::spawn(async move {
            loop {
                let Ok((mut stream, _)) = tcp.accept().await else {
                    return;
                };
                let answers = answers.clone();
                tokio::spawn(async move {
                    let length = stream.read_u16().await.unwrap();
                    let mut question = vec![0u8; usize::from(length)];
                    stream.read_exact(&mut question).await.unwrap();
                    let reply = reply(&question, &answers, false);
                    let mut framed = (reply.len() as u16).to_be_bytes().to_vec();
                    framed.extend_from_slice(&reply);
                    stream.write_all(&framed).await.unwrap();
                });
            }
        });
        Self {
            addr,
            table,
            truncate,
        }
    }

    fn put(&self, name: &str, kind: u16, data: Vec<Vec<u8>>) {
        let mut table = self.table.lock().unwrap();
        if data.is_empty() {
            table.remove(&(name.to_string(), kind));
        } else {
            table.insert((name.to_string(), kind), data);
        }
    }

    /// `name` is a zone's apex, delegated to `servers` (none: it is not one).
    pub(crate) fn ns(&self, name: &str, servers: &[&str]) {
        let data = servers
            .iter()
            .map(|server| {
                let mut data = Vec::new();
                for label in server.trim_end_matches('.').split('.') {
                    data.push(label.len() as u8);
                    data.extend_from_slice(label.as_bytes());
                }
                data.push(0);
                data
            })
            .collect();
        self.put(name, NS, data);
    }

    /// `name`'s TXT records are `texts` (none: it has none).
    pub(crate) fn txt(&self, name: &str, texts: &[&str]) {
        let data = texts
            .iter()
            .map(|text| {
                let mut data = vec![text.len() as u8];
                data.extend_from_slice(text.as_bytes());
                data
            })
            .collect();
        self.put(name, TXT, data);
    }

    /// `name`'s CNAME is `target` (a mail provider's DKIM record, `notify::mail::records`).
    pub(crate) fn cname(&self, name: &str, target: &str) {
        let mut data = Vec::new();
        for label in target.trim_end_matches('.').split('.') {
            data.push(label.len() as u8);
            data.extend_from_slice(label.as_bytes());
        }
        data.push(0);
        self.put(name, super::super::lookup::model::CNAME, vec![data]);
    }

    /// `name`'s A records are `ips`.
    pub(crate) fn a(&self, name: &str, ips: &[Ipv4Addr]) {
        self.put(name, A, ips.iter().map(|ip| ip.octets().to_vec()).collect());
    }

    pub(crate) fn aaaa(&self, name: &str, ips: &[Ipv6Addr]) {
        self.put(
            name,
            AAAA,
            ips.iter().map(|ip| ip.octets().to_vec()).collect(),
        );
    }

    pub(crate) fn resolver(&self) -> Resolver {
        Resolver::new(vec![self.addr])
    }
}

/// The answer to `question` from `table`: every record of the asked name and type, the name
/// pointing back at the question; NXDOMAIN when the name holds nothing of any type.
fn reply(question: &[u8], table: &Table, truncate: bool) -> Vec<u8> {
    let mut position = 12;
    let mut labels = Vec::new();
    while question[position] != 0 {
        let length = usize::from(question[position]);
        labels.push(
            String::from_utf8_lossy(&question[position + 1..position + 1 + length]).to_string(),
        );
        position += 1 + length;
    }
    let end = position + 5;
    let name = labels.join(".").to_ascii_lowercase();
    let kind = u16::from_be_bytes([question[position + 1], question[position + 2]]);
    let table = table.lock().unwrap();
    let exists = table.keys().any(|(held, _)| *held == name);
    let records = if truncate {
        Vec::new()
    } else {
        table.get(&(name, kind)).cloned().unwrap_or_default()
    };
    let mut flags: u16 = 0x8180;
    if !exists {
        flags |= 3;
    }
    if truncate {
        flags |= 0x0200;
    }
    let mut answer = question[..2].to_vec();
    answer.extend_from_slice(&flags.to_be_bytes());
    for count in [1u16, records.len() as u16, 0, 0] {
        answer.extend_from_slice(&count.to_be_bytes());
    }
    answer.extend_from_slice(&question[12..end]);
    for data in records {
        answer.extend_from_slice(&[0xc0, 12]);
        answer.extend_from_slice(&kind.to_be_bytes());
        answer.extend_from_slice(&1u16.to_be_bytes());
        answer.extend_from_slice(&60u32.to_be_bytes());
        answer.extend_from_slice(&(data.len() as u16).to_be_bytes());
        answer.extend_from_slice(&data);
    }
    answer
}

#[test]
fn a_question_is_written_and_an_answer_with_pointers_read() {
    let question = model::query(0x1234, "Example.COM.", TXT).unwrap();
    assert_eq!(&question[..2], &[0x12, 0x34]);
    assert_eq!(&question[12..25], b"\x07Example\x03COM\x00");
    assert!(model::query(1, &format!("{}.com", "a".repeat(64)), A).is_err());
    assert!(model::query(1, "", A).is_err());

    // A CNAME whose target points back into the question, then its A.
    let mut answer = vec![0x12, 0x34, 0x81, 0x80, 0, 1, 0, 2, 0, 0, 0, 0];
    answer.extend_from_slice(&question[12..29]);
    answer.extend_from_slice(&[0xc0, 12, 0, 5, 0, 1, 0, 0, 0, 60, 0, 6]);
    answer.extend_from_slice(&[3, b'w', b'w', b'w', 0xc0, 12]);
    answer.extend_from_slice(&[0xc0, 41, 0, 1, 0, 1, 0, 0, 0, 60, 0, 4, 203, 0, 113, 7]);
    let read = model::parse(0x1234, &answer).unwrap();
    assert_eq!(read.rcode, 0);
    assert_eq!(read.records[0].data, Data::Cname("www.example.com".into()));
    assert_eq!(read.records[1].name, "www.example.com");
    assert_eq!(read.records[1].data, Data::A(Ipv4Addr::new(203, 0, 113, 7)));

    // Another question's answer, a pointer forward and a cut answer are refused.
    assert!(model::parse(0x9999, &answer).is_err());
    let mut forward = answer.clone();
    forward[29] = 0xc0;
    forward[30] = 200;
    assert!(model::parse(0x1234, &forward).is_err());
    assert!(model::parse(0x1234, &answer[..answer.len() - 2]).is_err());
}

#[tokio::test]
async fn the_lookup_reads_txt_and_addresses_and_a_missing_name_holds_nothing() {
    let dns = StandIn::start().await;
    dns.txt("_hub-verify.spare-domain.com", &["abc", "other"]);
    dns.a("spare-domain.com", &[Ipv4Addr::new(203, 0, 113, 7)]);
    dns.aaaa("spare-domain.com", &["2001:db8::7".parse().unwrap()]);
    let resolver = dns.resolver();
    assert_eq!(
        resolver.txt("_hub-verify.spare-domain.com").await.unwrap(),
        ["abc", "other"]
    );
    let (four, six) = resolver.addresses("Spare-Domain.com").await.unwrap();
    assert_eq!(four, [Ipv4Addr::new(203, 0, 113, 7)]);
    assert_eq!(six, ["2001:db8::7".parse::<Ipv6Addr>().unwrap()]);
    assert!(
        resolver
            .txt("nothing.example.net")
            .await
            .unwrap()
            .is_empty()
    );

    // An answer too large for UDP is asked again over TCP.
    dns.truncate.store(true, Ordering::SeqCst);
    assert_eq!(
        resolver.txt("_hub-verify.spare-domain.com").await.unwrap(),
        ["abc", "other"]
    );
}

#[tokio::test]
async fn a_resolver_that_does_not_answer_is_said_and_none_set_is_said() {
    // A socket nobody reads: the lookup gives up after its deadline, and says so.
    let silent = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let resolver = Resolver::new(vec![silent.local_addr().unwrap()]);
    let failed = resolver.txt("spare-domain.com").await.unwrap_err();
    assert!(failed.contains("did not answer"), "{failed}");
    let none = Resolver::default()
        .txt("spare-domain.com")
        .await
        .unwrap_err();
    assert!(none.contains("DEVAGOTCHI_HUB_RESOLVERS"), "{none}");
}

#[test]
fn the_resolvers_come_from_the_setting_else_the_system() {
    let env = |value: &'static str| {
        move |name: &str| (name == "DEVAGOTCHI_HUB_RESOLVERS").then(|| value.to_string())
    };
    let set = Resolver::from_env(env("1.1.1.1, [2606:4700::1111]:53,9.9.9.9:5353"), None).unwrap();
    assert_eq!(
        set,
        Resolver::new(vec![
            "1.1.1.1:53".parse().unwrap(),
            "[2606:4700::1111]:53".parse().unwrap(),
            "9.9.9.9:5353".parse().unwrap()
        ])
    );
    assert!(Resolver::from_env(env("not-an-address"), None).is_err());
    let system = Resolver::from_env(
        |_| None,
        Some("# made by the system\nnameserver 127.0.0.11\nsearch example\nnameserver fe80::1%eth0\n"),
    )
    .unwrap();
    assert_eq!(
        system,
        Resolver::new(vec![
            "127.0.0.11:53".parse().unwrap(),
            "[fe80::1]:53".parse().unwrap()
        ])
    );
}
