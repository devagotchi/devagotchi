//! `hosts_names` (migration 0068): the service's own names, each with its part, where it came
//! from and what its last check found. No decisions here: which name may hold what is `service`.

use devagotchi_contracts::BridgeResult;
use sqlx::Row as _;

use super::model::{CertificateProof, DnsProof, Entry, NameKind, NameSource};
use super::paths::model::Part;
use crate::engine::store::{Store, secs, transaction, unsecs};

const COLUMNS: &str =
    "name, kind, part, source, dns, certificate, message, checked_at, added_by, added_at";

fn dns_of(text: &str) -> DnsProof {
    match text {
        "here" => DnsProof::Here,
        "elsewhere" => DnsProof::Elsewhere,
        "missing" => DnsProof::Missing,
        "unknown" => DnsProof::Unknown,
        _ => DnsProof::Unchecked,
    }
}

fn dns_text(dns: DnsProof) -> &'static str {
    match dns {
        DnsProof::Unchecked => "unchecked",
        DnsProof::Here => "here",
        DnsProof::Elsewhere => "elsewhere",
        DnsProof::Missing => "missing",
        DnsProof::Unknown => "unknown",
    }
}

fn certificate_of(text: &str) -> CertificateProof {
    match text {
        "valid" => CertificateProof::Valid,
        "untrusted" => CertificateProof::Untrusted,
        "failed" => CertificateProof::Failed,
        _ => CertificateProof::Unchecked,
    }
}

fn certificate_text(certificate: CertificateProof) -> &'static str {
    match certificate {
        CertificateProof::Unchecked => "unchecked",
        CertificateProof::Valid => "valid",
        CertificateProof::Untrusted => "untrusted",
        CertificateProof::Failed => "failed",
    }
}

fn entry(row: &sqlx::any::AnyRow) -> Result<Entry, sqlx::Error> {
    let kind: String = row.try_get(1)?;
    let part: Option<String> = row.try_get(2)?;
    let source: String = row.try_get(3)?;
    let dns: String = row.try_get(4)?;
    let certificate: String = row.try_get(5)?;
    let checked_at: Option<i64> = row.try_get(7)?;
    Ok(Entry {
        name: row.try_get(0)?,
        kind: if kind == "address" {
            NameKind::Address
        } else {
            NameKind::Name
        },
        part: part.as_deref().and_then(Part::parse),
        source: if source == "install" {
            NameSource::Install
        } else {
            NameSource::Admin
        },
        dns: dns_of(&dns),
        certificate: certificate_of(&certificate),
        message: row.try_get(6)?,
        checked_at: checked_at.map(unsecs),
        added_by: row.try_get(8)?,
        added_at: unsecs(row.try_get(9)?),
    })
}

/// Every name on the list, the oldest first.
pub async fn all(store: &Store) -> BridgeResult<Vec<Entry>> {
    transaction!(store, |c| {
        let rows = sqlx::query(sqlx::AssertSqlSafe(format!(
            "SELECT {COLUMNS} FROM hosts_names ORDER BY added_at, name"
        )))
        .fetch_all(&mut *c)
        .await?;
        Ok(rows.iter().map(entry).collect::<Result<Vec<_>, _>>()?)
    })
}

/// The install's names: each one missing is written, with its part when no other name holds that
/// part; a name already on the list keeps what Cloud Admin made of it. Returns how many were new.
pub async fn seed(
    store: &Store,
    names: &[(String, NameKind, Option<Part>)],
    now: u64,
) -> BridgeResult<usize> {
    transaction!(store, |c| {
        let mut made = 0;
        for (name, kind, part) in names {
            let held: Option<String> = match part {
                Some(part) => {
                    sqlx::query_scalar("SELECT name FROM hosts_names WHERE part = $1")
                        .bind(part.as_str())
                        .fetch_optional(&mut *c)
                        .await?
                }
                None => None,
            };
            let part = part.filter(|_| held.is_none()).map(Part::as_str);
            made += sqlx::query(
                "INSERT INTO hosts_names (name, kind, part, source, added_by, added_at)
                 VALUES ($1, $2, $3, 'install', 'install', $4) ON CONFLICT (name) DO NOTHING",
            )
            .bind(name)
            .bind(kind.as_str())
            .bind(part)
            .bind(secs(now))
            .execute(&mut *c)
            .await?
            .rows_affected();
        }
        Ok(made as usize)
    })
}

/// `name` on the list with `part` (none: every part under its path): added if it is new, its part
/// changed if not. A part another name held moves here. Returns the name that gave the part up.
pub async fn put(
    store: &Store,
    name: &str,
    kind: NameKind,
    part: Option<Part>,
    by: &str,
    now: u64,
) -> BridgeResult<Option<String>> {
    transaction!(store, |c| {
        let moved: Option<String> = match part {
            Some(part) => sqlx::query_scalar(
                "UPDATE hosts_names SET part = NULL WHERE part = $1 AND name <> $2 RETURNING name",
            )
            .bind(part.as_str())
            .bind(name)
            .fetch_optional(&mut *c)
            .await?,
            None => None,
        };
        sqlx::query(
            "INSERT INTO hosts_names (name, kind, part, source, added_by, added_at)
             VALUES ($1, $2, $3, 'admin', $4, $5)
             ON CONFLICT (name) DO UPDATE SET part = EXCLUDED.part",
        )
        .bind(name)
        .bind(kind.as_str())
        .bind(part.map(Part::as_str))
        .bind(by)
        .bind(secs(now))
        .execute(&mut *c)
        .await?;
        Ok(moved)
    })
}

/// `name` off the list; false when it was not on it.
pub async fn remove(store: &Store, name: &str) -> BridgeResult<bool> {
    transaction!(store, |c| {
        let gone = sqlx::query("DELETE FROM hosts_names WHERE name = $1")
            .bind(name)
            .execute(&mut *c)
            .await?
            .rows_affected();
        Ok(gone == 1)
    })
}

/// What a check of `name` found.
pub async fn checked(
    store: &Store,
    name: &str,
    dns: DnsProof,
    certificate: CertificateProof,
    message: Option<&str>,
    now: u64,
) -> BridgeResult<()> {
    transaction!(store, |c| {
        sqlx::query(
            "UPDATE hosts_names SET dns = $1, certificate = $2, message = $3, checked_at = $4
             WHERE name = $5",
        )
        .bind(dns_text(dns))
        .bind(certificate_text(certificate))
        .bind(message.map(|message| message.chars().take(600).collect::<String>()))
        .bind(secs(now))
        .bind(name)
        .execute(&mut *c)
        .await?;
        Ok(())
    })
}
