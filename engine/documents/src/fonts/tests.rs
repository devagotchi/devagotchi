//! A pack built in a temporary directory from made-up bytes: the checks are on checksums,
//! paths and licenses, so no real font is needed.

use super::*;

const FAKE_FONT: &[u8] = b"OTTO not a real font";
const FAKE_WOFF2: &[u8] = b"wOF2 not a real font";

fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn face(file: &str, role: Role) -> Face {
    Face {
        file: file.into(),
        family: "Libertinus Serif".into(),
        style: Style::Regular,
        role,
        license: "OFL-1.1".into(),
        license_file: "LICENSES/OFL-1.1.txt".into(),
        sha256: sha(FAKE_FONT),
        web: Some(WebFile {
            file: "web/LibertinusSerif-Regular.woff2".into(),
            sha256: sha(FAKE_WOFF2),
        }),
    }
}

/// A pack of one text face and one mono face, written into `dir`, with `edit` applied to its
/// manifest first.
fn pack(dir: &Path, edit: impl FnOnce(&mut Manifest)) {
    for folder in ["text", "mono", "web", "LICENSES"] {
        std::fs::create_dir_all(dir.join(folder)).unwrap();
    }
    std::fs::write(dir.join("text/LibertinusSerif-Regular.otf"), FAKE_FONT).unwrap();
    std::fs::write(dir.join("mono/DejaVuSansMono.ttf"), FAKE_FONT).unwrap();
    std::fs::write(dir.join("web/LibertinusSerif-Regular.woff2"), FAKE_WOFF2).unwrap();
    std::fs::write(
        dir.join("LICENSES/OFL-1.1.txt"),
        "SIL Open Font License 1.1",
    )
    .unwrap();
    let mut mono = face("mono/DejaVuSansMono.ttf", Role::Mono);
    mono.web = None;
    let mut manifest = Manifest {
        faces: vec![face("text/LibertinusSerif-Regular.otf", Role::Text), mono],
    };
    edit(&mut manifest);
    std::fs::write(
        dir.join(MANIFEST),
        serde_json::to_vec_pretty(&manifest).unwrap(),
    )
    .unwrap();
}

#[test]
fn a_pack_whose_files_match_verifies_and_serves_faces_by_role() {
    let dir = tempfile::tempdir().unwrap();
    pack(dir.path(), |_| {});
    let verified = verify(dir.path()).unwrap();
    let text: Vec<_> = verified.faces(Role::Text).collect();
    assert_eq!(text.len(), 1);
    assert_eq!(text[0].file, "text/LibertinusSerif-Regular.otf");
    assert_eq!(verified.faces(Role::Mono).count(), 1);
    assert_eq!(verified.faces(Role::Math).count(), 0);
    assert!(verified.path(text[0]).is_file());
}

#[test]
fn a_changed_font_byte_fails_its_checksum() {
    let dir = tempfile::tempdir().unwrap();
    pack(dir.path(), |_| {});
    std::fs::write(dir.path().join("mono/DejaVuSansMono.ttf"), b"OTTO changed").unwrap();
    let refused = verify(dir.path()).unwrap_err();
    assert_eq!(refused.code, REFUSAL_FONTS_DAMAGED);
    assert!(refused.message.contains("SHA-256"), "{}", refused.message);
}

#[test]
fn a_changed_woff2_copy_fails_its_checksum() {
    let dir = tempfile::tempdir().unwrap();
    pack(dir.path(), |_| {});
    std::fs::write(
        dir.path().join("web/LibertinusSerif-Regular.woff2"),
        b"wOF2 changed",
    )
    .unwrap();
    assert_eq!(verify(dir.path()).unwrap_err().code, REFUSAL_FONTS_DAMAGED);
}

#[test]
fn a_removed_license_file_fails_the_pack() {
    let dir = tempfile::tempdir().unwrap();
    pack(dir.path(), |_| {});
    std::fs::remove_file(dir.path().join("LICENSES/OFL-1.1.txt")).unwrap();
    let refused = verify(dir.path()).unwrap_err();
    assert_eq!(refused.code, REFUSAL_FONTS_LICENSE);
    assert!(
        refused.message.contains("license file"),
        "{}",
        refused.message
    );
}

#[test]
fn a_license_outside_the_allowed_list_fails_the_pack() {
    for license in ["GPL-3.0", "LicenseRef-GUST-Font-License", "proprietary", ""] {
        let dir = tempfile::tempdir().unwrap();
        pack(dir.path(), |manifest| {
            manifest.faces[0].license = license.into();
        });
        assert_eq!(
            verify(dir.path()).unwrap_err().code,
            REFUSAL_FONTS_LICENSE,
            "{license}"
        );
    }
}

#[test]
fn a_file_outside_its_role_folder_or_the_pack_is_refused() {
    for file in [
        "mono/LibertinusSerif-Regular.otf",
        "LibertinusSerif-Regular.otf",
        "text/../mono/DejaVuSansMono.ttf",
        "../text/LibertinusSerif-Regular.otf",
        "/text/LibertinusSerif-Regular.otf",
        "text",
    ] {
        let dir = tempfile::tempdir().unwrap();
        pack(dir.path(), |manifest| manifest.faces[0].file = file.into());
        let refused = verify(dir.path()).unwrap_err();
        assert_eq!(refused.code, REFUSAL_FONTS_DAMAGED, "{file}");
    }
    let dir = tempfile::tempdir().unwrap();
    pack(dir.path(), |manifest| {
        manifest.faces[0].license_file = "text/LibertinusSerif-Regular.otf".into();
    });
    assert_eq!(verify(dir.path()).unwrap_err().code, REFUSAL_FONTS_DAMAGED);
}

#[test]
fn a_manifest_with_an_unknown_field_or_role_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    pack(dir.path(), |_| {});
    let path = dir.path().join(MANIFEST);
    let mut value: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    value["faces"][0]["weight"] = 400.into();
    std::fs::write(&path, value.to_string()).unwrap();
    assert_eq!(verify(dir.path()).unwrap_err().code, REFUSAL_FONTS_DAMAGED);
    value["faces"][0].as_object_mut().unwrap().remove("weight");
    value["faces"][0]["role"] = "core".into();
    std::fs::write(&path, value.to_string()).unwrap();
    assert_eq!(verify(dir.path()).unwrap_err().code, REFUSAL_FONTS_DAMAGED);
}

#[test]
fn a_directory_without_a_manifest_is_missing_and_not_located() {
    let empty = tempfile::tempdir().unwrap();
    assert_eq!(
        verify(empty.path()).unwrap_err().code,
        REFUSAL_FONTS_MISSING
    );
    let full = tempfile::tempdir().unwrap();
    pack(full.path(), |_| {});
    let order = [empty.path().to_path_buf(), full.path().to_path_buf()];
    assert_eq!(locate(&order), Some(full.path()));
    assert_eq!(locate(&order[..1]), None);
}

#[test]
fn the_search_order_is_configured_then_environment_then_beside_the_binary() {
    let configured = [PathBuf::from("first"), PathBuf::from("second")];
    let order = search_order(
        &configured,
        Some(PathBuf::from("from-env")),
        Some(Path::new("bin")),
    );
    let share = Path::new("share").join("devagotchi").join("fonts");
    let mut expected = vec![
        PathBuf::from("first"),
        PathBuf::from("second"),
        PathBuf::from("from-env"),
        Path::new("bin").join(&share),
        Path::new("bin").join("..").join(&share),
    ];
    if cfg!(target_os = "linux") {
        expected.push(Path::new("/usr").join(&share));
    }
    assert_eq!(order, expected);
}
