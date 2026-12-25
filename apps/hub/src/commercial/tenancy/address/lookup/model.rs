//! A DNS question and its answer in the wire format (RFC 1035 §4.1, with EDNS(0), RFC 6891):
//! what a lookup sends, and what it reads back (addresses, CNAME, NS and TXT records). No IO here.

use std::net::{Ipv4Addr, Ipv6Addr};

/// The record types a lookup asks for or reads.
pub const A: u16 = 1;
/// A zone's nameservers (RFC 1035 §3.3.11).
pub const NS: u16 = 2;
pub const CNAME: u16 = 5;
pub const TXT: u16 = 16;
pub const AAAA: u16 = 28;
const OPT: u16 = 41;
/// The class every question here is in: the internet.
const IN: u16 = 1;
/// How large an answer over UDP may be (the DNS flag day 2020's advice): larger ones are
/// truncated, and asked again over TCP.
pub const UDP_PAYLOAD: u16 = 1232;

/// The answer's response code: no error, or the name does not exist.
pub const NOERROR: u8 = 0;
pub const NXDOMAIN: u8 = 3;

/// A record of an answer, as read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Data {
    A(Ipv4Addr),
    Aaaa(Ipv6Addr),
    Cname(String),
    /// A nameserver's name, lowercase, without the trailing dot.
    Ns(String),
    /// A TXT record's strings, joined (RFC 7208 §3.3 reads a long record so).
    Txt(String),
    Other,
}

/// One record of the answer section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    /// Its owner name, lowercase, without the trailing dot.
    pub name: String,
    pub data: Data,
}

/// What the server answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub rcode: u8,
    /// The answer did not fit (`TC`): ask again over TCP.
    pub truncated: bool,
    pub records: Vec<Record>,
}

/// The labels of `name`, each 1 to 63 bytes, 255 bytes in all on the wire.
fn labels(name: &str) -> Result<Vec<&str>, String> {
    let name = name.trim_end_matches('.');
    let labels: Vec<&str> = name.split('.').collect();
    let fits = !name.is_empty()
        && name.len() <= 253
        && labels.iter().all(|label| (1..=63).contains(&label.len()));
    if fits {
        Ok(labels)
    } else {
        Err(format!("{name:?} is not a name DNS can look up"))
    }
}

/// The question `name`, type `kind`, with recursion asked for and an EDNS(0) record that says
/// how large an answer may come back over UDP.
pub fn query(id: u16, name: &str, kind: u16) -> Result<Vec<u8>, String> {
    let mut message = Vec::with_capacity(64);
    message.extend_from_slice(&id.to_be_bytes());
    // Flags: a standard query, recursion desired.
    message.extend_from_slice(&0x0100u16.to_be_bytes());
    // One question, no answers, no authority, one additional (the OPT record).
    for count in [1u16, 0, 0, 1] {
        message.extend_from_slice(&count.to_be_bytes());
    }
    for label in labels(name)? {
        message.push(label.len() as u8);
        message.extend_from_slice(label.as_bytes());
    }
    message.push(0);
    message.extend_from_slice(&kind.to_be_bytes());
    message.extend_from_slice(&IN.to_be_bytes());
    // OPT: the root name, its type, the UDP payload size as its class, no flags, no options.
    message.push(0);
    message.extend_from_slice(&OPT.to_be_bytes());
    message.extend_from_slice(&UDP_PAYLOAD.to_be_bytes());
    message.extend_from_slice(&[0, 0, 0, 0, 0, 0]);
    Ok(message)
}

fn short() -> String {
    "the DNS answer was cut short".to_string()
}

fn u16_at(message: &[u8], at: usize) -> Result<u16, String> {
    let bytes = message.get(at..at + 2).ok_or_else(short)?;
    Ok(u16::from_be_bytes([bytes[0], bytes[1]]))
}

/// The name at `at`, following compression pointers (§4.1.4), and where the bytes after it
/// start. A pointer may only point back, so a loop cannot be built.
fn name_at(message: &[u8], at: usize) -> Result<(String, usize), String> {
    let mut labels: Vec<String> = Vec::new();
    let mut position = at;
    let mut after = None;
    loop {
        let length = *message.get(position).ok_or_else(short)?;
        match length {
            0 => {
                return Ok((
                    labels.join(".").to_ascii_lowercase(),
                    after.unwrap_or(position + 1),
                ));
            }
            pointer if pointer & 0xc0 == 0xc0 => {
                let target = usize::from(u16_at(message, position)? & 0x3fff);
                if target >= position {
                    return Err("a DNS answer pointed forward in a name".into());
                }
                after.get_or_insert(position + 2);
                position = target;
            }
            label if label <= 63 => {
                let start = position + 1;
                let end = start + usize::from(label);
                let bytes = message.get(start..end).ok_or_else(short)?;
                labels.push(String::from_utf8_lossy(bytes).into_owned());
                if labels.len() > 127 {
                    return Err("a DNS answer held a name too long".into());
                }
                position = end;
            }
            _ => return Err("a DNS answer held a label it cannot have".into()),
        }
    }
}

/// The answer to the question with `id`.
pub fn parse(id: u16, message: &[u8]) -> Result<Answer, String> {
    if u16_at(message, 0)? != id {
        return Err("the DNS answer was to another question".into());
    }
    let flags = u16_at(message, 2)?;
    if flags & 0x8000 == 0 {
        return Err("the DNS server sent a question, not an answer".into());
    }
    let questions = u16_at(message, 4)?;
    let answers = u16_at(message, 6)?;
    let mut position = 12;
    for _ in 0..questions {
        position = name_at(message, position)?.1 + 4;
    }
    let mut records = Vec::new();
    for _ in 0..answers {
        let (name, at) = name_at(message, position)?;
        let kind = u16_at(message, at)?;
        let length = usize::from(u16_at(message, at + 8)?);
        let start = at + 10;
        let data = message.get(start..start + length).ok_or_else(short)?;
        let data = match (kind, data.len()) {
            (A, 4) => Data::A(Ipv4Addr::new(data[0], data[1], data[2], data[3])),
            (AAAA, 16) => {
                let mut octets = [0u8; 16];
                octets.copy_from_slice(data);
                Data::Aaaa(Ipv6Addr::from(octets))
            }
            (CNAME, _) => Data::Cname(name_at(message, start)?.0),
            (NS, _) => Data::Ns(name_at(message, start)?.0),
            (TXT, _) => Data::Txt(text_of(data)?),
            _ => Data::Other,
        };
        records.push(Record { name, data });
        position = start + length;
    }
    Ok(Answer {
        rcode: (flags & 0x000f) as u8,
        truncated: flags & 0x0200 != 0,
        records,
    })
}

/// A TXT record's character strings (each a length and its bytes), joined.
fn text_of(data: &[u8]) -> Result<String, String> {
    let mut text = Vec::new();
    let mut position = 0;
    while position < data.len() {
        let length = usize::from(data[position]);
        let part = data
            .get(position + 1..position + 1 + length)
            .ok_or_else(short)?;
        text.extend_from_slice(part);
        position += 1 + length;
    }
    Ok(String::from_utf8_lossy(&text).into_owned())
}
