//! `ai check`'s lifecycle contract: the project file's stage, promotion and policy defaults, and
//! the canonical surfaces it names (`surfaces`), each of which the checkout must hold.

use super::*;

#[test]
fn lifecycle_promotion_and_policy_schema_drift_require_explicit_reconciliation() {
    // The repository's own files: the project file, and every surface it names.
    let actual = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let named: Value =
        serde_json::from_slice(&fs::read(actual.join(".ai/project.json")).unwrap()).unwrap();
    let surfaces = &named["surfaces"];
    let mut files = vec![".ai/project.json".to_owned()];
    files.push(surfaces["capture_schema"].as_str().unwrap().to_owned());
    for path in surfaces["required"].as_array().unwrap() {
        files.push(path.as_str().unwrap().to_owned());
    }
    let temp = tempfile::tempdir().unwrap();
    let repo = temp.path();
    for file in &files {
        let destination = repo.join(file);
        fs::create_dir_all(destination.parent().unwrap()).unwrap();
        fs::copy(actual.join(file), destination).unwrap();
    }
    check_contracts(repo).unwrap();
    // A surface the project file names and the checkout lacks is refused by its path.
    let last = files.last().unwrap();
    fs::remove_file(repo.join(last)).unwrap();
    let missing = check_contracts(repo).unwrap_err().to_string();
    assert!(missing.contains(last.as_str()), "{missing}");
    fs::copy(actual.join(last), repo.join(last)).unwrap();
    let file = repo.join(".ai/project.json");
    let original: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    let mut project = original.clone();
    project["stage"] = json!("production");
    project["release_mode"] = json!("production");
    fs::write(&file, serde_json::to_vec(&project).unwrap()).unwrap();
    assert!(check_contracts(repo).is_err());
    project["production_promotion"] = json!({
        "approval":"https://example.invalid/review/1","candidate":"sha256:candidate",
        "evidence":"https://example.invalid/evidence/1","date":"2026-11-10"
    });
    fs::write(&file, serde_json::to_vec(&project).unwrap()).unwrap();
    check_contracts(repo).unwrap();
    project = original.clone();
    project["alpha_readiness"] = json!("confirmed");
    fs::write(&file, serde_json::to_vec(&project).unwrap()).unwrap();
    assert!(check_contracts(repo).is_err());
    project["alpha_acceptance"] = json!("https://example.invalid/acceptance/1");
    fs::write(&file, serde_json::to_vec(&project).unwrap()).unwrap();
    check_contracts(repo).unwrap();
    project = original.clone();
    project["policy_defaults"]["merge"] = json!("validated");
    fs::write(&file, serde_json::to_vec(&project).unwrap()).unwrap();
    assert!(
        check_contracts(repo)
            .unwrap_err()
            .to_string()
            .contains("default drift")
    );
    fs::write(&file, serde_json::to_vec(&original).unwrap()).unwrap();
    fs::write(repo.join(&files[1]), b"{}").unwrap();
    assert!(
        check_contracts(repo)
            .unwrap_err()
            .to_string()
            .contains("schema drift")
    );
}
