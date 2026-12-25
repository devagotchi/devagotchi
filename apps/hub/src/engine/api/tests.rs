use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use devagotchi_contracts::{Ai, AiFacet, Effect, HttpMethod};

use super::*;
use crate::identity::accounts::api_keys::scope_for;

fn snake_case(name: &str) -> bool {
    !name.is_empty()
        && name.split('_').count() >= 2
        && name.split('_').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

#[test]
fn every_endpoint_follows_the_pattern() {
    let mut names = BTreeSet::new();
    let mut routes = BTreeSet::new();
    for endpoint in endpoints() {
        assert!(
            snake_case(endpoint.name),
            "{}: <domain>_<verb> in snake_case",
            endpoint.name
        );
        assert!(
            names.insert(endpoint.name),
            "{} is declared twice",
            endpoint.name
        );
        assert!(
            endpoint.path.starts_with("/api/v1/"),
            "{}: {}",
            endpoint.name,
            endpoint.path
        );
        assert!(
            routes.insert((endpoint.method.as_str(), endpoint.path)),
            "{} {} is declared twice",
            endpoint.method.as_str(),
            endpoint.path
        );
        assert!(
            !endpoint.output.is_empty(),
            "{}: names its answer type",
            endpoint.name
        );
    }
    assert!(!names.is_empty());
}

/// ADR 0027 point 1: an endpoint behind a flag names a boolean flag a domain declares and lists
/// the refusal that flag's kind answers; one behind an entitlement lists `not_in_plan` and
/// `plan_limit`.
#[test]
fn every_gate_an_endpoint_declares_is_one_the_hub_has_and_its_refusal_is_listed() {
    use crate::ops::flags::model::{FlagType, Kind, find};
    use devagotchi_contracts::GateRefusal;
    for endpoint in endpoints() {
        if let Some(key) = endpoint.flag() {
            let flag = find(key)
                .unwrap_or_else(|| panic!("{}: no domain declares the flag {key}", endpoint.name));
            assert_eq!(
                flag.flag_type(),
                FlagType::Boolean,
                "{}: a gate's flag is on or off",
                endpoint.name
            );
            let refusal = match flag.kind {
                Kind::Release { .. } => GateRefusal::NotAvailable,
                Kind::Ops => GateRefusal::TurnedOff,
            };
            assert!(
                endpoint.refusals.contains(&refusal.code()),
                "{}: behind {key}, it lists {}",
                endpoint.name,
                refusal.code()
            );
        }
        if endpoint.entitlement().is_some() {
            for refusal in [GateRefusal::NotInPlan, GateRefusal::PlanLimit] {
                assert!(
                    endpoint.refusals.contains(&refusal.code()),
                    "{}: behind an entitlement, it lists {}",
                    endpoint.name,
                    refusal.code()
                );
            }
        }
    }
}

#[test]
fn every_domain_is_named_once_in_snake_case() {
    let mut seen = BTreeSet::new();
    for (domain, endpoints) in domains() {
        assert!(
            domain.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'),
            "{domain}"
        );
        assert!(seen.insert(domain), "{domain} is listed twice");
        assert!(!endpoints.is_empty(), "{domain} lists no endpoint");
    }
}

/// The live plan a `Later` reason names: the work order (`poam.md`, `.ai/poam.md`) or `<file>` in
/// one of `.ai/<category>/plans/` (ADR 0034). A plan that is done or superseded
/// is in its category's `archive/`, and no reason may lean on it.
fn plan(file: &str) -> Option<PathBuf> {
    let ai = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.ai");
    if file == "poam.md" {
        return Some(ai.join(file));
    }
    let found: Vec<PathBuf> = std::fs::read_dir(&ai)
        .ok()?
        .flatten()
        .map(|category| category.path().join("plans").join(file))
        .filter(|path| path.is_file())
        .collect();
    // Two categories holding a plan of one name would make a reason ambiguous: refused, never
    // resolved by which comes first.
    assert!(
        found.len() <= 1,
        "{file} names more than one plan: {found:?}"
    );
    found.into_iter().next()
}

/// The names of the MCP tools the hub serves.
fn served() -> BTreeSet<String> {
    crate::clients::mcp::tool_names().into_iter().collect()
}

/// A `Later` reason starts with `<plan>.md <row>: ` and then says why; the plan is a live plan in
/// `.ai/<category>/plans/`, or the POA&M, with a table row of that id.
fn names_a_plan_row(why: &str) -> Result<(), String> {
    let refuse = |what: &str| {
        Err(format!(
            "later, but {what}: start with `<plan>.md <row>: `, then say why (`{why}`)"
        ))
    };
    let Some((row_of, rest)) = why.split_once(": ") else {
        return refuse("no plan row");
    };
    let Some((file, row)) = row_of.split_once(' ') else {
        return refuse("no plan row");
    };
    if rest.trim().is_empty() {
        return refuse("nothing after the row");
    }
    if !file.ends_with(".md") || file.contains(['/', '\\']) {
        return refuse("no plan file");
    }
    let Some(plan) = plan(file).and_then(|path| std::fs::read_to_string(path).ok()) else {
        return refuse(&format!("no live plan `{file}` in .ai/<category>/plans/"));
    };
    let starts = format!("| {row} |");
    if !plan.lines().any(|line| line.starts_with(&starts)) {
        return refuse(&format!("`{file}` has no row `{row}`"));
    }
    Ok(())
}

/// What is wrong with how `endpoint`, of `domain`, says an AI may call it: a tool the hub does
/// not serve, or one with another scope than the scope map's (`None` on both sides: no API key
/// may call it), or an anchor outside its domain; a person-only reason that is empty; a later
/// one that names no plan row.
fn ai_problems(domain: &str, endpoint: &Endpoint, served: &BTreeSet<String>) -> Vec<String> {
    let name = endpoint.name;
    let mut problems = Vec::new();
    match endpoint.ai {
        Ai::Tool(facet) => {
            if !served.contains(facet.tool) {
                problems.push(format!(
                    "{name}: names the MCP tool `{}`, which the hub does not serve",
                    facet.tool
                ));
            }
            match (scope_for(facet.tool), facet.scope) {
                (Some(scope), Some(said)) if scope.as_str() == said => {}
                (None, None) => {}
                (Some(scope), Some(said)) => problems.push(format!(
                    "{name}: its tool `{}` needs the scope `{}`, not `{said}`",
                    facet.tool,
                    scope.as_str(),
                )),
                (Some(scope), None) => problems.push(format!(
                    "{name}: its tool `{}` needs the scope `{}`, not none",
                    facet.tool,
                    scope.as_str(),
                )),
                (None, Some(said)) => problems.push(format!(
                    "{name}: its tool `{}` has no scope in the hub's scope map, not `{said}`",
                    facet.tool
                )),
            }
            let parts: Vec<&str> = facet.anchor.split('.').collect();
            let shaped = parts.len() == 3
                && parts.iter().all(|part| {
                    !part.is_empty()
                        && part.bytes().all(|b| {
                            b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_'
                        })
                });
            if !shaped || parts[0] != domain {
                problems.push(format!(
                    "{name}: its anchor `{}` is not `{domain}.<screen>.<control>`",
                    facet.anchor
                ));
            }
        }
        Ai::PersonOnly(why) => {
            if why.trim().is_empty() {
                problems.push(format!("{name}: person only, without saying why"));
            }
        }
        Ai::Later(why) => {
            if let Err(problem) = names_a_plan_row(why) {
                problems.push(format!("{name}: {problem}"));
            }
        }
    }
    problems
}

/// Every endpoint says how an AI may call it (`agenticff-factory-flow.md` §3.1): as a tool the
/// hub serves, with the scope its scope map gives that tool; only a person, saying why; or
/// later, naming the plan row that makes it a tool.
#[test]
fn every_endpoint_says_how_an_ai_may_call_it() {
    let served = served();
    let mut problems = Vec::new();
    for (domain, endpoints) in domains() {
        for endpoint in endpoints {
            problems.extend(ai_problems(domain, endpoint, &served));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// A stand-in for an endpoint that is also a tool, in a domain of its own, so each refusal can
/// be shown. It names `machine_add`, a tool the hub serves, with that tool's scope; only its
/// `ai` is read.
const FACET: AiFacet = AiFacet {
    tool: "machine_add",
    scope: Some("machines.manage"),
    effect: Effect::Write,
    anchor: "fixture.add.name",
};

const STAND_IN: Endpoint = Endpoint {
    name: "fixture_add",
    method: HttpMethod::Post,
    path: "/api/v1/fixture/add",
    input: Some("FixtureAdd"),
    output: "FixtureAdded",
    refusals: &[],
    ai: Ai::Tool(FACET),
    gate: None,
};

#[test]
fn a_tool_endpoint_names_a_tool_the_hub_serves_with_its_scope() {
    let served = served();
    let check = |facet: AiFacet| {
        ai_problems(
            "fixture",
            &Endpoint {
                ai: Ai::Tool(facet),
                ..STAND_IN
            },
            &served,
        )
    };
    assert_eq!(check(FACET), Vec::<String>::new());
    assert_eq!(
        check(AiFacet {
            tool: "machine_ad",
            ..FACET
        }),
        vec![
            "fixture_add: names the MCP tool `machine_ad`, which the hub does not serve",
            "fixture_add: its tool `machine_ad` has no scope in the hub's scope map, not `machines.manage`",
        ]
    );
    assert_eq!(
        check(AiFacet {
            scope: Some("machines.read"),
            ..FACET
        }),
        vec![
            "fixture_add: its tool `machine_add` needs the scope `machines.manage`, not `machines.read`"
        ]
    );
    assert_eq!(
        check(AiFacet {
            scope: None,
            ..FACET
        }),
        vec!["fixture_add: its tool `machine_add` needs the scope `machines.manage`, not none"]
    );
    // A tool closed to API keys says so with no scope, as the scope map does.
    assert_eq!(
        check(AiFacet {
            tool: "connection_add",
            scope: None,
            ..FACET
        }),
        Vec::<String>::new()
    );
    for anchor in [
        "machines.add.name",
        "fixture.add",
        "fixture..name",
        "fixture.Add.name",
    ] {
        assert_eq!(
            check(AiFacet { anchor, ..FACET }),
            vec![format!(
                "fixture_add: its anchor `{anchor}` is not `fixture.<screen>.<control>`"
            )],
        );
    }
}

#[test]
fn a_reason_says_why_and_a_later_one_names_its_plan_row() {
    let served = BTreeSet::new();
    let check = |ai: Ai| ai_problems("fixture", &Endpoint { ai, ..STAND_IN }, &served);
    assert!(check(Ai::PersonOnly("sign-in: only the person signs in")).is_empty());
    assert_eq!(check(Ai::PersonOnly(" ")).len(), 1);
    assert!(check(Ai::Later("agenticff-factory-flow.md F3: the first action")).is_empty());
    for why in [
        "",
        "later",
        "F3: no plan file",
        "agenticff-factory-flow.md F3:",
        "agenticff-factory-flow.md F3: ",
        "agenticff-factory-flow.md F99: no such row",
        "no-such-plan.md F3: no such plan",
        "../plans/agenticff-factory-flow.md F3: a path, not a plan in the folder",
    ] {
        assert_eq!(check(Ai::Later(why)).len(), 1, "{why}");
    }
}
