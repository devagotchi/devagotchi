use super::{FOLDERS, NOT_UPLOADED, carried, lay_out};

#[test]
fn every_file_of_deploy_compose_is_uploaded_or_named_as_not() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../deploy/compose");
    let (_, files) = FOLDERS
        .iter()
        .find(|(name, _)| *name == "deploy/compose")
        .unwrap();
    let mut on_disk: Vec<String> = std::fs::read_dir(&root)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    on_disk.sort();
    let mut named: Vec<String> = files
        .iter()
        .map(|(file, _)| file.to_string())
        .chain(NOT_UPLOADED.iter().map(|(file, _)| file.to_string()))
        .collect();
    named.sort();
    assert_eq!(
        on_disk, named,
        "deploy/compose holds a file this build neither uploads nor names"
    );
}

#[test]
fn a_layout_has_the_installers_files_with_lf_line_endings() {
    let dir = tempfile::tempdir().unwrap();
    let out = lay_out("deploy/compose", dir.path()).unwrap();
    assert_eq!(out.file_name().unwrap(), "compose");
    for file in [
        "install.sh",
        "env.sh",
        "compose.yaml",
        "update.sh",
        "backup.sh",
    ] {
        let text = std::fs::read_to_string(out.join(file)).unwrap();
        assert!(!text.contains('\r'), "{file} keeps a CR");
        assert!(!text.is_empty(), "{file} is empty");
    }
}

#[test]
fn only_a_carried_folder_is_laid_out() {
    assert!(carried("deploy/compose"));
    assert!(!carried("deploy"));
    let dir = tempfile::tempdir().unwrap();
    assert!(lay_out("engine", dir.path()).is_err());
}

#[test]
fn each_uploaded_file_has_the_sha256_of_what_is_laid_out() {
    use sha2::{Digest, Sha256};
    let dir = tempfile::tempdir().unwrap();
    let out = lay_out("deploy/compose", dir.path()).unwrap();
    let hashes = super::hashes("deploy/compose");
    assert!(hashes.iter().any(|(file, _)| *file == "install.sh"));
    for (file, hash) in hashes {
        let bytes = std::fs::read(out.join(file)).unwrap();
        let digest: String = Sha256::digest(&bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(digest, hash, "{file}");
    }
    assert!(super::hashes("engine").is_empty());
}
