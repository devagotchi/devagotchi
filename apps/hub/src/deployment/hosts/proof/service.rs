//! Checking a name (ADR 0011): where DNS points it, and whether the hub answers on it over HTTPS
//! with a certificate a browser trusts. The hub sends a part's requests to its own name only once
//! both hold ([`crate::deployment::hosts::model::Entry::proven`]); until then the path on the name a request
//! came on serves it.

use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

use super::super::model::{CertificateProof, DnsProof, Entry, NameKind};
use crate::commercial::tenancy::address::lookup::service::Resolver;
use crate::deployment::dns::model::Address;

/// The edge the hub checks its names through (`host:port`), deploy-time: the bundled Caddy over
/// the stack's own network, so a server whose router does not loop its own public address back
/// still checks its certificates. Unset: each name as the world reaches it.
pub const EDGE_ENV: &str = "DEVAGOTCHI_HUB_EDGE";

/// How long one check waits for an answer.
const TIMEOUT: Duration = Duration::from_secs(15);

/// What one check found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub dns: DnsProof,
    pub certificate: CertificateProof,
    pub message: Option<String>,
}

/// Where DNS points `entry`'s name, against the server's public `address`.
async fn dns(resolver: &Resolver, address: Address, entry: &Entry) -> (DnsProof, Option<String>) {
    let ours: Vec<IpAddr> = address
        .ipv4
        .map(IpAddr::V4)
        .into_iter()
        .chain(address.ipv6.map(IpAddr::V6))
        .collect();
    if entry.kind == NameKind::Address {
        let here = entry
            .name
            .parse::<IpAddr>()
            .is_ok_and(|ip| ours.contains(&ip));
        return if here {
            (DnsProof::Here, None)
        } else {
            (DnsProof::Unknown, None)
        };
    }
    if ours.is_empty() {
        return (
            DnsProof::Unknown,
            Some("the server's public address is not set (install.sh --ip), so where this name points is not checked".into()),
        );
    }
    match resolver.addresses(&entry.name).await {
        Ok((v4, v6)) => {
            let found: Vec<IpAddr> = v4
                .into_iter()
                .map(IpAddr::V4)
                .chain(v6.into_iter().map(IpAddr::V6))
                .collect();
            if found.is_empty() {
                (
                    DnsProof::Missing,
                    Some("it has no A or AAAA record yet".into()),
                )
            } else if found.iter().any(|ip| ours.contains(ip)) {
                (DnsProof::Here, None)
            } else {
                let list: Vec<String> = found.iter().map(IpAddr::to_string).collect();
                (
                    DnsProof::Elsewhere,
                    Some(format!("it points at {}, not this server", list.join(", "))),
                )
            }
        }
        Err(why) => (
            DnsProof::Missing,
            Some(format!("DNS did not answer for it: {why}")),
        ),
    }
}

/// The address the name's HTTPS check dials: the edge when one is set and the name is a name.
async fn dial(entry: &Entry, edge: Option<&str>) -> Option<SocketAddr> {
    let edge = edge.filter(|_| entry.kind == NameKind::Name)?;
    tokio::net::lookup_host(edge).await.ok()?.next()
}

fn client(entry: &Entry, through: Option<SocketAddr>, trusting: bool) -> Option<reqwest::Client> {
    let mut builder = reqwest::Client::builder()
        .timeout(TIMEOUT)
        .redirect(reqwest::redirect::Policy::none());
    if let Some(addr) = through {
        builder = builder.resolve(&entry.name, addr);
    }
    if !trusting {
        // Only to tell an untrusted certificate from no answer: nothing is sent, and nothing the
        // answer says is believed.
        builder = builder.tls_danger_accept_invalid_certs(true);
    }
    builder.build().ok()
}

fn https_url(entry: &Entry) -> String {
    match entry.name.parse::<IpAddr>() {
        Ok(IpAddr::V6(ip)) => format!("https://[{ip}]/healthz"),
        _ => format!("https://{}/healthz", entry.name),
    }
}

/// Whether the hub answers on `entry` over HTTPS, and with what certificate.
async fn certificate(entry: &Entry, edge: Option<&str>) -> (CertificateProof, Option<String>) {
    if entry.name == "localhost" {
        return (
            CertificateProof::Unchecked,
            Some("this machine's own name: never given a certificate".into()),
        );
    }
    let through = dial(entry, edge).await;
    let url = https_url(entry);
    let Some(trusting) = client(entry, through, true) else {
        return (CertificateProof::Failed, Some("no HTTPS client".into()));
    };
    match trusting.get(&url).send().await {
        Ok(answer) if answer.status().is_success() => (CertificateProof::Valid, None),
        Ok(answer) => (
            CertificateProof::Failed,
            Some(format!(
                "it answered {} over HTTPS, not this hub's health",
                answer.status().as_u16()
            )),
        ),
        Err(trusted_error) => {
            let untrusted = match client(entry, through, false) {
                Some(any) => any.get(&url).send().await.is_ok(),
                None => false,
            };
            if untrusted {
                (
                    CertificateProof::Untrusted,
                    Some("its certificate is one browsers do not trust".into()),
                )
            } else {
                (
                    CertificateProof::Failed,
                    Some(format!("no answer over HTTPS: {trusted_error}")),
                )
            }
        }
    }
}

/// Check `entry`: its DNS, then its certificate.
pub async fn check(
    resolver: &Resolver,
    address: Address,
    edge: Option<&str>,
    entry: &Entry,
) -> Found {
    let (dns, dns_message) = dns(resolver, address, entry).await;
    let (certificate, certificate_message) = certificate(entry, edge).await;
    let message = match (dns_message, certificate_message) {
        (None, None) => None,
        (Some(one), None) | (None, Some(one)) => Some(one),
        (Some(dns), Some(certificate)) => Some(format!("{dns}; {certificate}")),
    };
    Found {
        dns,
        certificate,
        message,
    }
}
