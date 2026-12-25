//! What each hub page the plan links is for (POA&M 249): a route is a page the hub serves (or the
//! commercial edition does, named here with where that was read), with the anchor it names; each
//! secret's `paste_on` is the page whose form takes that input (`TYPED_ON`, one table, each row
//! naming the code of that form and what it holds), or its step has the operator type it at the
//! prompt that takes it (`TYPED_AT`), or it is kept on the operator's computer by its Vaultix-shaped
//! reference and typed in its step's own field on the setup run's page (`into_the_vault`,
//! `VAULT_FORM`); and no
//! step links a page the engine refuses that change on
//! (a flag with a page of its own, `Flag::home`, is changed there and refused `changed_elsewhere`
//! on Settings › Flags).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{inputs, read, runbook, steps, support};

/// The commercial edition's own pages the plan links: served by the commercial repository, not by
/// core, so this test cannot open them. Each with where it was read.
const COMMERCIAL: [(&str, &str); 1] = [(
    "/cloud/revenue/payments",
    "devagotchi-cloud's apps/web/src/routes/(ops)/cloud/revenue/payments (Revenue › Payments: \
     billingProvidersConnect, the keys checked with the provider first), and its setup.ts, which \
     sends the setup guide's payments step there in place of core's /billing/providers, which \
     core does not serve; read 2026-12-23",
)];

/// Where a secret is typed, and the code whose form takes it there.
struct Typed {
    input: &'static str,
    page: &'static str,
    /// The file of the form, or `None` for a commercial page ([`COMMERCIAL`]).
    form: Option<&'static str>,
    /// What that file holds that makes it this input's form.
    holds: &'static [&'static str],
}

const PROVIDERS_PAGE: &str = "apps/web/src/routes/(ops)/cloud/settings/providers/+page.svelte";

/// The code that takes a secret on the setup run's own page (POA&M 324): the page's route, the
/// field that sends it, and the save through the one seam (`devagotchi_vault::source`).
const VAULT_FORM: [(&str, &str); 4] = [
    (
        "services/deployment/deploy/src/view/page.rs",
        ".route(\"/deploy/{run}/secret\", post(secret))",
    ),
    (
        "apps/web/src/api/deploy.ts",
        "fetch(`/deploy/${run}/secret`",
    ),
    (
        "apps/web/src/views/deploy/SecretField.svelte",
        "onsave?.(ask.reference, typed)",
    ),
    (
        "services/deployment/deploy/src/run/asks/desk.rs",
        "source.save(&reference, &value)",
    ),
];

/// Whether the secret input `id` is kept by reference on the operator's computer: its `value` is
/// its reference (`vaultix://…#NAME`), and the setup run's page takes it.
pub fn into_the_vault(setup: &Value, id: &str) -> bool {
    inputs(setup).into_iter().any(|input| {
        input["id"] == id
            && input["secret"] == true
            && input["value"]
                .as_str()
                .is_some_and(|value| value.starts_with("vaultix://") && value.contains('#'))
    })
}
const CLAIM_PAGE: &str = "apps/web/src/routes/(access)/claim/+page.svelte";
const SIGN_IN_CARDS: &str = "apps/hub/src/identity/web/sign_in_cards.rs";

/// Each secret the operator types on a page of the hub: the one table `paste_on` is held to.
const TYPED_ON: [Typed; 7] = [
    Typed {
        input: "dns_token",
        page: "/cloud/settings/providers",
        form: Some(PROVIDERS_PAGE),
        holds: &["call(providersConnect, input)"],
    },
    Typed {
        input: "mail_account",
        page: "/cloud/settings/providers",
        form: Some(PROVIDERS_PAGE),
        holds: &["call(providersConnect, input)"],
    },
    Typed {
        input: "builtin_password",
        page: "/claim",
        form: Some(CLAIM_PAGE),
        holds: &["call(identityClaim, { code: typed, password })"],
    },
    Typed {
        input: "owner_account",
        page: "/claim",
        form: Some(CLAIM_PAGE),
        holds: &["call(identityMasterMake"],
    },
    // Cloud Admin › Settings › Sign-in is the hub's server-drawn `/admin`, a card per provider
    // (`id="sign-in-{name}"`), saved by `POST /admin/sign-in/{name}`: no page of the app takes
    // sign-in clients yet (commercial-launch 4.5).
    Typed {
        input: "google_sign_in",
        page: "/admin#sign-in-google",
        form: Some(SIGN_IN_CARDS),
        holds: &["name: \"google\"", "id=\\\"sign-in-{name}\\\""],
    },
    Typed {
        input: "github_sign_in",
        page: "/admin#sign-in-github",
        form: Some(SIGN_IN_CARDS),
        holds: &["name: \"github\"", "id=\\\"sign-in-{name}\\\""],
    },
    Typed {
        input: "payment_keys",
        page: "/cloud/revenue/payments",
        form: None,
        holds: &[],
    },
];

/// Each secret the operator types at a prompt in their own terminal: the command whose prompt
/// takes it (`operator_runs`).
const TYPED_AT: [(&str, &str); 2] = [
    ("registry_token", "docker login ghcr.io"),
    ("mail_account", "providers connect smtp"),
];

/// The app's routes (`apps/web/src/routes`, route groups left out, a page where a `+page.svelte` is),
/// each with its folder.
fn ui_routes(dir: &Path, prefix: &str, out: &mut BTreeMap<String, PathBuf>) {
    if dir.join("+page.svelte").is_file() {
        let route = if prefix.is_empty() { "/" } else { prefix };
        out.insert(route.to_string(), dir.to_path_buf());
    }
    for entry in std::fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        if !entry.path().is_dir() {
            continue;
        }
        let name = entry.file_name().into_string().unwrap();
        let next = if name.starts_with('(') {
            prefix.to_string()
        } else {
            format!("{prefix}/{name}")
        };
        ui_routes(&entry.path(), &next, out);
    }
}

/// Whether `route` is a page the hub serves, with its anchor: a page of the app whose folder's
/// views hold `id="<anchor>"`, a server-drawn page of the panel (`OPS` in
/// `apps/hub/src/deployment/hosts/paths/model.rs`) whose anchor is one `TYPED_ON` names, or a page of the
/// commercial edition's ([`COMMERCIAL`]).
pub(super) fn route_exists(route: &str) -> bool {
    let (path, anchor) = match route.split_once('#') {
        Some((path, anchor)) => (path, Some(anchor)),
        None => (route, None),
    };
    let mut routes = BTreeMap::new();
    ui_routes(
        &support::workspace_root().join("apps/web/src/routes"),
        "",
        &mut routes,
    );
    if let Some(dir) = routes.get(path) {
        let Some(anchor) = anchor else { return true };
        return std::fs::read_dir(dir).unwrap().any(|file| {
            let file = file.unwrap().path();
            file.extension().is_some_and(|ext| ext == "svelte")
                && std::fs::read_to_string(&file)
                    .unwrap()
                    .contains(&format!("id=\"{anchor}\""))
        });
    }
    let ops = read("apps/hub/src/deployment/hosts/paths/model.rs");
    let ops = ops
        .lines()
        .find(|line| line.starts_with("const OPS:"))
        .expect("the panel's paths");
    if ops.contains(&format!("\"{path}\"")) {
        return anchor.is_none() || TYPED_ON.iter().any(|typed| typed.page == route);
    }
    COMMERCIAL.iter().any(|(page, _)| *page == route)
}

#[test]
fn every_secret_is_typed_on_the_page_whose_form_takes_it() {
    let (setup, _, _) = runbook();
    let secrets: BTreeSet<&str> = inputs(&setup)
        .into_iter()
        .filter(|input| input["secret"] == true)
        .map(|input| input["id"].as_str().unwrap())
        .collect();
    for typed in &TYPED_ON {
        assert!(
            secrets.contains(typed.input),
            "{} is a secret input",
            typed.input
        );
        assert!(
            route_exists(typed.page),
            "{}: {} is no page",
            typed.input,
            typed.page
        );
        match typed.form {
            Some(form) => {
                let code = read(form);
                for needle in typed.holds {
                    assert!(
                        code.contains(needle),
                        "{form} holds `{needle}` ({})",
                        typed.input
                    );
                }
            }
            None => assert!(
                COMMERCIAL.iter().any(|(page, _)| *page == typed.page),
                "{}: a page with no form here is the commercial edition's",
                typed.input
            ),
        }
    }
    for (file, holds) in VAULT_FORM {
        assert!(read(file).contains(holds), "{file} holds `{holds}`");
    }
    for secret in &secrets {
        assert!(
            TYPED_ON.iter().any(|typed| typed.input == *secret)
                || TYPED_AT.iter().any(|(input, _)| input == secret)
                || into_the_vault(&setup, secret),
            "{secret}: the page or the prompt that takes it is in TYPED_ON or TYPED_AT, or it is kept in the vault"
        );
    }
    for step in steps(&setup) {
        let id = &step["id"];
        let page = step["paste_on"].as_str();
        let terminal = step["operator_runs"].as_str().unwrap_or_default();
        for need in step["needs"].as_array().into_iter().flatten() {
            let need = need.as_str().unwrap();
            if !secrets.contains(need) {
                continue;
            }
            let on_its_page = TYPED_ON
                .iter()
                .any(|typed| typed.input == need && Some(typed.page) == page);
            let at_its_prompt = TYPED_AT
                .iter()
                .any(|(input, command)| *input == need && terminal.contains(command));
            let in_its_field = page.is_none() && into_the_vault(&setup, need);
            assert!(
                on_its_page || at_its_prompt || in_its_field,
                "{id}: {need} is pasted on {page:?}, which is not the page whose form takes it, \
                 and no command of the step prompts for it"
            );
        }
    }
}

/// The flags with a page of their own (`home: Some(..)` in their declaration): key, then page.
fn flag_homes() -> BTreeMap<String, String> {
    let mut homes = BTreeMap::new();
    for file in support::rust_files_under(&support::workspace_root().join("apps/hub/src")) {
        let text = std::fs::read_to_string(&file).unwrap();
        let mut rest = text.as_str();
        while let Some(at) = rest.find("home: Some(\"") {
            let before = &rest[..at];
            let key = before
                .rfind("key: \"")
                .map(|start| &before[start + 6..])
                .and_then(|key| key.split('"').next())
                .unwrap_or_else(|| panic!("{}: a home with no key before it", file.display()));
            let after = &rest[at + "home: Some(\"".len()..];
            let home = after.split('"').next().unwrap();
            homes.insert(key.to_string(), home.to_string());
            rest = after;
        }
    }
    homes
}

#[test]
fn no_step_links_a_page_the_engine_refuses_that_change_on() {
    let (setup, _, _) = runbook();
    let homes = flag_homes();
    assert_eq!(
        homes.get("tenancy.sign_up").map(String::as_str),
        Some("/cloud/signups/waiting#sign-up"),
        "the sign-up rule's own page"
    );
    for home in homes.values() {
        assert!(
            route_exists(home),
            "{home}: a flag's own page is a page of the app"
        );
    }
    for step in steps(&setup) {
        let mut routes: Vec<&str> = step["links"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|link| link["route"].as_str())
            .collect();
        routes.extend(step["paste_on"].as_str());
        for route in routes {
            if let Some(key) = route.strip_prefix("/cloud/settings/flags#") {
                assert!(
                    !homes.contains_key(key),
                    "{}: Settings › Flags refuses {key} (changed_elsewhere); link {}",
                    step["id"],
                    homes[key]
                );
            }
        }
    }
    let sign_ups = steps(&setup)
        .into_iter()
        .find(|step| step["hub_setup"] == "sign_up")
        .expect("a step the sign-up rule marks done");
    assert!(
        sign_ups["links"]
            .as_array()
            .unwrap()
            .iter()
            .any(|link| link["route"] == Value::from(homes["tenancy.sign_up"].as_str())),
        "the sign-up step links the rule's own page"
    );
}
