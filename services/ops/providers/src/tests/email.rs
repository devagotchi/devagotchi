//! The email entries: where to sign up, make the key and read the guide, the records a sending
//! domain publishes, and a custom server's choices.

use super::*;

#[test]
fn every_email_entry_says_where_to_sign_up_make_its_key_read_its_guide_and_what_its_domain_needs() {
    let emails: Vec<&Provider> = of_kind(Kind::Email).collect();
    assert!(
        emails.len() >= 18,
        "the mailbox presets, custom SMTP and the senders"
    );
    for provider in emails {
        let id = &provider.id;
        let hosts = provider.hosts();
        // `create`: where the key, app password or SMTP login is made (the runbook's
        // `catalog:email/<id>#create`); `docs`: the vendor's own guide; `sign-up`, unless there
        // is no vendor.
        for needed in ["create", "docs"] {
            assert!(provider.links.contains_key(needed), "{id}: a {needed} link");
        }
        if provider.vendor != "smtp" {
            assert!(
                provider.links.contains_key("sign-up"),
                "{id}: a sign-up link"
            );
        }
        for (link_id, link) in &provider.links {
            let problems = link_problems(link_id, link, &hosts);
            assert!(problems.is_empty(), "{id}: {problems:?}");
        }
        // The records its sending domain publishes: DMARC always, each name with the domain in
        // it, each value naming only the domain or the entry's own credentials.
        assert!(
            provider
                .domain_records
                .iter()
                .any(|record| record.purpose == RecordPurpose::Dmarc),
            "{id}: a DMARC record"
        );
        let mut asked: BTreeSet<&str> =
            provider.credentials.iter().map(|c| c.id.as_str()).collect();
        asked.insert("domain");
        for record in &provider.domain_records {
            assert!(record.name.ends_with("{domain}"), "{id}: {}", record.name);
            for template in [Some(record.name.as_str()), record.value.as_deref()]
                .into_iter()
                .flatten()
            {
                for name in placeholders(template) {
                    assert!(asked.contains(name), "{id}: {template} names {name}");
                }
            }
            if record.purpose == RecordPurpose::Spf {
                let mechanism = record.value.as_deref().unwrap_or_default();
                assert!(
                    mechanism.starts_with("include:"),
                    "{id}: SPF is a mechanism: {mechanism}"
                );
                assert_eq!(record.record_type, RecordType::Txt, "{id}");
            }
            assert_eq!(
                record.priority.is_some(),
                record.record_type == RecordType::Mx,
                "{id}: only an MX record has a priority"
            );
            assert!(
                !record.per_account() || record.note.is_some(),
                "{id}: a record the vendor makes says where to copy it"
            );
        }
        // An API entry and an SMTP preset alike say which is which.
        assert!(matches!(provider.via(), Via::Api | Via::Smtp), "{id}");
        assert_eq!(
            provider.preset(),
            matches!(&provider.connect, Connect::Smtp { host, .. } if placeholders(host).is_empty()),
            "{id}"
        );
    }
    // The mailbox providers' presets, and the senders, each by its id.
    for id in [
        "smtp",
        "gmail",
        "microsoft-365",
        "zoho",
        "fastmail",
        "icloud",
        "proton",
        "proton-bridge",
        "postmark",
        "resend",
        "sendgrid",
        "mailgun",
        "mailgun-eu",
        "amazon-ses",
        "brevo",
        "mailjet",
        "sparkpost",
        "sparkpost-eu",
    ] {
        assert!(find(Kind::Email, id).is_some(), "{id}");
    }
}

#[test]
fn only_email_entries_list_domain_records_and_a_secret_is_never_a_choice() {
    for provider in all() {
        assert_eq!(
            provider.kind == Kind::Email,
            !provider.domain_records.is_empty(),
            "{}",
            provider.id
        );
        for credential in &provider.credentials {
            assert!(
                !(credential.secret
                    && (!credential.choices.is_empty() || credential.default.is_some())),
                "{}: {} is secret, so it is typed",
                provider.id,
                credential.id
            );
            if let Some(default) = &credential.default
                && !credential.choices.is_empty()
            {
                assert!(
                    credential.choices.contains(default),
                    "{}: {}",
                    provider.id,
                    credential.id
                );
            }
        }
    }
}
