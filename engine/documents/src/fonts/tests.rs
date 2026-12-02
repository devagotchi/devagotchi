//! The embedded pack is the committed one and covers every role; and an added pack built in a
//! temporary directory from made-up bytes, for what a broken one is refused with (the checks
//! are on paths and roles, so no real font is needed).

use super::*;

const FAKE_FONT: &[u8] = b"OTTO not a real font";

fn committed() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fonts")
}

/// A pack of one face per role in `roles`, written into `dir`, with `edit` applied to its
/// manifest first.
fn pack(dir: &Path, roles: &[Role], edit: impl FnOnce(&mut Manifest)) {
    let mut faces = Vec::new();
    for role in roles {
        std::fs::create_dir_all(dir.join(role.folder())).unwrap();
        let file = format!("{}/Face.otf", role.folder());
        std::fs::write(dir.join(&file), FAKE_FONT).unwrap();
        faces.push(Face {
            file,
            family: "Added Face".into(),
            style: Style::Regular,
            role: *role,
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
fn the_embedded_pack_is_the_committed_one_and_covers_every_role() {
    let pack = embedded().unwrap();
    for role in Role::ALL {
        assert!(pack.faces(role).count() > 0, "no {} face", role.folder());
    }
    let listed: Manifest =
        serde_json::from_slice(&std::fs::read(committed().join(MANIFEST)).unwrap()).unwrap();
    let mut built_in: Vec<&str> = EMBEDDED_FILES.iter().map(|(file, _)| *file).collect();
    let mut on_disk: Vec<&str> = listed.faces.iter().map(|face| face.file.as_str()).collect();
    built_in.sort_unstable();
    on_disk.sort_unstable();
    assert_eq!(
        built_in, on_disk,
        "EMBEDDED_FILES and fonts.json list different files"
    );
    for (file, bytes) in EMBEDDED_FILES {
        assert_eq!(
            bytes,
            std::fs::read(committed().join(file)).unwrap(),
            "{file}"
        );
    }
    for (name, text) in LICENSES {
        let path = committed().join("LICENSES").join(name);
        // The text as committed, whatever line endings this checkout gave it (`-text` keeps
        // upstream's).
        assert_eq!(text.as_bytes(), std::fs::read(&path).unwrap(), "{name}");
    }
    let licenses = std::fs::read_dir(committed().join("LICENSES"))
        .unwrap()
        .count();
    assert_eq!(licenses, LICENSES.len(), "a license file is not built in");
}

#[test]
fn load_with_no_added_directory_is_the_embedded_pack_with_bytes() {
    let pack = load(&[]).unwrap();
    let faces = read_faces(&pack, &[Role::Text]);
    assert_eq!(faces.len(), 4);
    assert!(
        faces
            .iter()
            .all(|(face, bytes)| face.role == Role::Text && !bytes.is_empty())
    );
}

#[test]
fn an_added_directory_adds_faces_after_the_embedded_ones() {
    let dir = tempfile::tempdir().unwrap();
    pack(dir.path(), &[Role::Text], |_| {});
    let pack = load(&[dir.path().to_path_buf()]).unwrap();
    let text: Vec<_> = pack.faces(Role::Text).collect();
    assert_eq!(text.len(), 5);
    assert_eq!(
        text[0].family, "Libertinus Serif",
        "the embedded face comes first"
    );
    assert_eq!(text[4].file, "text/Face.otf");
    let faces = read_faces(&pack, &[Role::Text]);
    assert_eq!(faces[4].1, FAKE_FONT);
}

#[test]
fn a_missing_manifest_or_listed_file_in_an_added_directory_is_refused() {
    let empty = tempfile::tempdir().unwrap();
    let refused = load(&[empty.path().to_path_buf()]).unwrap_err();
    assert_eq!(refused.code, REFUSAL_FONTS_MISSING);

    let dir = tempfile::tempdir().unwrap();
    pack(dir.path(), &[Role::Mono], |_| {});
    std::fs::remove_file(dir.path().join("mono/Face.otf")).unwrap();
    let refused = load(&[dir.path().to_path_buf()]).unwrap_err();
    assert_eq!(refused.code, REFUSAL_FONTS_MISSING);
    assert!(refused.message.contains("missing"), "{}", refused.message);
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
        pack(dir.path(), &[Role::Text], |manifest| {
            manifest.faces[0].file = file.into()
        });
        let refused = load(&[dir.path().to_path_buf()]).unwrap_err();
        assert_eq!(refused.code, REFUSAL_FONTS_DAMAGED, "{file}");
    }
}

#[test]
fn a_manifest_with_an_unknown_field_or_role_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    pack(dir.path(), &[Role::Text], |_| {});
    let path = dir.path().join(MANIFEST);
    let mut value: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    value["faces"][0]["weight"] = 400.into();
    std::fs::write(&path, value.to_string()).unwrap();
    let added = [dir.path().to_path_buf()];
    assert_eq!(load(&added).unwrap_err().code, REFUSAL_FONTS_DAMAGED);
    value["faces"][0].as_object_mut().unwrap().remove("weight");
    value["faces"][0]["role"] = "core".into();
    std::fs::write(&path, value.to_string()).unwrap();
    assert_eq!(load(&added).unwrap_err().code, REFUSAL_FONTS_DAMAGED);
}
