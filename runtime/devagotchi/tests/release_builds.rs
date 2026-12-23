//! Every commit on main is built and attested; only a tag publishes; a pull request builds
//! nothing here (dist-workspace.toml `pr-run-mode = "skip"`; ci.yml builds and tests every
//! platform on a pull request). From 2b3feec to 86b9d8b the release workflow passed on main
//! with every build job skipped, so no hub image or archive of main existed to deploy, and
//! nothing failed. This reads `.github/workflows/release.yml` and fails if that can recur.
//!
//! The build runs as two jobs since #402, one per half of dist's matrix: the macOS targets
//! (`build-local-artifacts-apple`, `matrix-apple`) beside every other (`build-local-artifacts`,
//! `matrix-main`), with the very same steps (the YAML anchor `build-local-steps`). Both must run
//! on main, both are attested by those shared steps, and the hub image, which carries every
//! build, waits for both (#406).

mod support;

use std::fs;

/// Each build job and the half of the matrix it runs.
const BUILD_JOBS: [(&str, &str); 2] = [
    ("build-local-artifacts", "matrix-main"),
    ("build-local-artifacts-apple", "matrix-apple"),
];
/// The condition a build job runs under, for its half of the matrix.
fn build_if(matrix: &str) -> String {
    format!(
        "if: ${{{{ fromJson(needs.plan.outputs.{matrix}).include[0] != null && (needs.plan.outputs.building == 'true' ||"
    )
}
const STEPS_DEFINED: &str = "steps: &build-local-steps";
const STEPS_SHARED: &str = "steps: *build-local-steps";
const BUILDING: &str =
    "building: ${{ startsWith(github.ref, 'refs/tags/') || github.ref == 'refs/heads/main' }}";
const PUBLISHING: &str = "publishing: ${{ startsWith(github.ref, 'refs/tags/') }}";
const ATTEST_IF: &str = "if: ${{ needs.plan.outputs.building == 'true' }}";
const HOST_IF: &str = "needs.plan.outputs.publishing == 'true'";
const IMAGE_IF: &str = "if: ${{ always() && needs.plan.result == 'success' && needs.build-local-artifacts.result == 'success' && (needs.plan.outputs.publishing != 'true' || needs.build-local-artifacts-apple.result == 'success') }}";

/// The lines of the job `name` (two-space indented key) up to the next job.
fn job<'a>(workflow: &'a str, name: &str) -> Option<&'a str> {
    let start = workflow.find(&format!("\n  {name}:\n"))? + 1;
    let rest = &workflow[start..];
    let body = rest.find('\n').map_or("", |line_end| &rest[line_end..]);
    let end = body
        .match_indices("\n  ")
        .find(|(at, _)| {
            let next = &body[at + 3..];
            next.starts_with(|c: char| c.is_ascii_alphabetic()) && !next.starts_with(' ')
        })
        .map_or(body.len(), |(at, _)| at);
    Some(&rest[..rest.len() - body.len() + end])
}

/// Why `workflow` would leave main unbuilt, unattested, or published, if it would.
fn main_builds(workflow: &str) -> Result<(), String> {
    let workflow = workflow.replace("\r\n", "\n");
    let on = workflow.find("\non:\n").ok_or("no `on:` block")?;
    let jobs = workflow.find("\njobs:\n").ok_or("no `jobs:` block")?;
    let trigger = &workflow[on..jobs];
    if !trigger.contains("branches: [main]") {
        return Err("a push to main does not start the release workflow".into());
    }
    if trigger
        .lines()
        .any(|line| line.trim_start().starts_with("pull_request"))
    {
        return Err("pull requests start the release build (pr-run-mode is skip)".into());
    }
    let plan = job(&workflow, "plan").ok_or("no plan job")?;
    for (output, what) in [(BUILDING, "building"), (PUBLISHING, "publishing")] {
        if !plan.contains(output) {
            return Err(format!("the plan job's `{what}` output is not `{output}`"));
        }
    }
    for (name, matrix) in BUILD_JOBS {
        let body = job(&workflow, name).ok_or_else(|| format!("no {name} job"))?;
        if !body.contains(&build_if(matrix)) {
            return Err(format!(
                "{name} does not run its half of the matrix ({matrix}) when `building` (main or a tag)"
            ));
        }
    }
    let local = job(&workflow, "build-local-artifacts").ok_or("no build-local-artifacts job")?;
    // The macOS half runs the same steps, its Attest included.
    if !local.contains(STEPS_DEFINED) {
        return Err("build-local-artifacts' steps are not the shared `build-local-steps`".into());
    }
    let apple = job(&workflow, "build-local-artifacts-apple")
        .ok_or("no build-local-artifacts-apple job")?;
    if !apple.contains(STEPS_SHARED) {
        return Err("build-local-artifacts-apple does not run the shared steps".into());
    }
    // The image carries every build: it waits for both halves.
    let image = job(&workflow, "custom-hub-image").ok_or("no custom-hub-image job")?;
    for (name, _) in BUILD_JOBS {
        if !image.contains(&format!("      - {name}\n")) {
            return Err(format!("custom-hub-image does not wait for {name}"));
        }
    }
    let attest = local.find("- name: Attest").ok_or("no Attest step")?;
    if !local[attest..].contains(ATTEST_IF) {
        return Err("the Attest step does not run on main".into());
    }
    let host = job(&workflow, "host").ok_or("no host job")?;
    if !host.contains(HOST_IF) {
        return Err("host is not limited to a tag (publishing)".into());
    }
    // On main the hub image follows the Linux and Windows half whatever the macOS half did
    // (POA&M 04: a macOS runner that never comes must not hold a server back); a tag's image
    // still needs every build. This exact condition, and no other, may be its own.
    let conditions: Vec<&str> = image
        .lines()
        .filter(|line| line.starts_with("    if:"))
        .collect();
    if conditions != [format!("    {IMAGE_IF}").as_str()] {
        return Err(format!(
            "custom-hub-image's condition is not `{IMAGE_IF}` (main builds the image when the Linux and Windows half succeeds; a tag needs macOS too)"
        ));
    }
    // The global artifacts and the install gate follow the local build: no condition of their
    // own may skip them on main.
    for name in ["build-global-artifacts", "custom-install-check"] {
        let body = job(&workflow, name).ok_or_else(|| format!("no {name} job"))?;
        if body.lines().any(|line| line.starts_with("    if:")) {
            return Err(format!(
                "{name} has its own condition, which may skip it on main"
            ));
        }
    }
    Ok(())
}

fn release_workflow() -> String {
    let path = support::workspace_root().join(".github/workflows/release.yml");
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

#[test]
fn every_main_commit_is_built_and_attested_and_only_a_tag_publishes() {
    if let Err(why) = main_builds(&release_workflow()) {
        panic!(".github/workflows/release.yml: {why}");
    }
}

/// The check fails on the workflow as it stood from 2b3feec to 86b9d8b, and on each other way
/// main could stop building.
#[test]
fn the_check_fails_where_main_would_not_build() {
    let good = release_workflow().replace("\r\n", "\n");
    let broken = [
        // 2b3feec: the build ran only for a tag, or for pr-run-mode "upload".
        good.replace(
            "needs.plan.outputs.building == 'true' ||",
            "needs.plan.outputs.publishing == 'true' ||",
        ),
        // Only the macOS half stops building on main.
        good.replace(
            &build_if("matrix-apple"),
            "if: ${{ fromJson(needs.plan.outputs.matrix-apple).include[0] != null && (needs.plan.outputs.publishing == 'true' ||",
        ),
        // The macOS half gets steps of its own, without the Attest.
        good.replace(STEPS_SHARED, "steps: []"),
        // #402: the image stopped waiting for the macOS builds it carries.
        good.replace(
            "      - build-local-artifacts\n      - build-local-artifacts-apple\n    if:",
            "      - build-local-artifacts\n    if:",
        ),
        // e94174a: main built but was never attested.
        good.replace(
            ATTEST_IF,
            "if: ${{ needs.plan.outputs.publishing == 'true' }}",
        ),
        good.replace(
            BUILDING,
            "building: ${{ startsWith(github.ref, 'refs/tags/') }}",
        ),
        good.replace("branches: [main]", "branches: [release]"),
        good.replace(HOST_IF, "needs.plan.outputs.building == 'true'"),
        good.replace(
            "  custom-hub-image:\n",
            "  custom-hub-image:\n    if: ${{ startsWith(github.ref, 'refs/tags/') }}\n",
        ),
        // POA&M 04: the image waits for macOS on main again.
        good.replace(
            "(needs.plan.outputs.publishing != 'true' || needs.build-local-artifacts-apple.result == 'success')",
            "needs.build-local-artifacts-apple.result == 'success'",
        ),
        // A tag's image no longer needs every build.
        good.replace(
            " && (needs.plan.outputs.publishing != 'true' || needs.build-local-artifacts-apple.result == 'success')",
            "",
        ),
        // The image goes ahead even when the Linux and Windows half failed.
        good.replace(" && needs.build-local-artifacts.result == 'success'", ""),
    ];
    for (n, workflow) in broken.iter().enumerate() {
        assert_ne!(
            workflow, &good,
            "case {n} changed nothing: the workflow moved"
        );
        assert!(main_builds(workflow).is_err(), "case {n} passed the check");
    }
}
