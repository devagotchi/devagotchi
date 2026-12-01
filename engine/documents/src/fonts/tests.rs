//! The committed pack loads; and a pack built in a temporary directory from made-up bytes,
//! for what a broken one is refused with (the checks are on paths and roles, so no real font
//! is needed).

use super::*;

const FAKE_FONT: &[u8] = b"OTTO not a real font";

/// A pack of one face per role, written into `dir`, with `edit` applied to its manifest first.
fn pack(dir: &Path, edit: impl FnOnce(&mut Manifest)) {
    let mut faces = Vec::new();
    for role in Role::ALL {
        std::fs::create_dir_all(dir.join(role.folder())).unwrap();
        let file = format!("{}/Face.otf", role.folder());
        std::fs::write(dir.join(&file), FAKE_FONT).unwrap();
        faces.push(Face {
            file,
            family: "Libertinus Serif".into(),
            style: Style::Regular,
            role,
        });
    }
    let mut manifest = Manifest { faces };
    edit(&mut manifest);
    std::fs::write(
        dir.join(MANIFEST),
        serde_json::to_vec_pretty(&manifest).unwrap(),
    )
    .unwrap();
}

#[test]
fn the_committed_pack_loads_and_covers_every_role() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("fonts");
    let pack = load(&dir).unwrap();
    for role in Role::ALL {
        assert!(pack.faces(role).count() > 0, "no {} face", role.folder());
    }
    for license in [
        "Libertinus-OFL.txt",
        "DejaVu-LICENSE.txt",
        "Inter-LICENSE.txt",
    ] {
        assert!(dir.join("LICENSES").join(license).is_file(), "{license}");
    }
}

#[test]
fn a_pack_whose_files_are_there_loads_and_serves_faces_by_role() {
    let dir = tempfile::tempdir().unwrap();
    pack(dir.path(), |_| {});
    let loaded = load(dir.path()).unwrap();
    let text: Vec<_> = loaded.faces(Role::Text).collect();
    assert_eq!(text.len(), 1);
    assert_eq!(text[0].file, "text/Face.otf");
    assert!(loaded.path(text[0]).is_file());
}

#[test]
fn a_missing_listed_file_or_a_role_without_a_face_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    pack(dir.path(), |_| {});
    std::fs::remove_file(dir.path().join("mono/Face.otf")).unwrap();
    let refused = load(dir.path()).unwrap_err();
    assert_eq!(refused.code, REFUSAL_FONTS_MISSING);
    assert!(refused.message.contains("missing"), "{}", refused.message);

    let dir = tempfile::tempdir().unwrap();
    pack(dir.path(), |manifest| {
        manifest.faces.retain(|face| face.role != Role::Math)
    });
    let refused = load(dir.path()).unwrap_err();
    assert_eq!(refused.code, REFUSAL_FONTS_MISSING);
    assert!(
        refused.message.contains("no math face"),
        "{}",
        refused.message
    );
}

#[test]
fn a_file_outside_its_role_folder_or_the_pack_is_refused() {
    for file in [
        "mono/Face.otf",
        "Face.otf",
        "text/../mono/Face.otf",
        "../text/Face.otf",
        "/text/Face.otf",
        "text",
    ] {
        let dir = tempfile::tempdir().unwrap();
        pack(dir.path(), |manifest| manifest.faces[0].file = file.into());
        let refused = load(dir.path()).unwrap_err();
        assert_eq!(refused.code, REFUSAL_FONTS_DAMAGED, "{file}");
    }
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
    assert_eq!(load(dir.path()).unwrap_err().code, REFUSAL_FONTS_DAMAGED);
    value["faces"][0].as_object_mut().unwrap().remove("weight");
    value["faces"][0]["role"] = "core".into();
    std::fs::write(&path, value.to_string()).unwrap();
    assert_eq!(load(dir.path()).unwrap_err().code, REFUSAL_FONTS_DAMAGED);
}

#[test]
fn a_directory_without_a_manifest_is_missing_and_not_located() {
    let empty = tempfile::tempdir().unwrap();
    assert_eq!(load(empty.path()).unwrap_err().code, REFUSAL_FONTS_MISSING);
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
        Path::new("bin").join("fonts"),
    ];
    if cfg!(target_os = "linux") {
        expected.push(PathBuf::from(BUILT_IN));
    }
    assert_eq!(order, expected);
}
