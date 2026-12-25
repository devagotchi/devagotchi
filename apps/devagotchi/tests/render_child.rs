//! `devagotchi render`, driven as the broker drives it: one job frame on stdin, one answer
//! frame on stdout (`.ai/machines/patterns/documents.md`, D3). The frames themselves are tested in
//! `services/machines/documents/src/render/tests.rs`; this proves the one binary routes to them, and
//! that the binary alone carries the font pack (documents plan, DOC1c).

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use devagotchi_documents::pdf::world::Day;
use devagotchi_documents::render::{Answer, DOCUMENT, Job, MARKDOWN, Setup, frame};

fn render(input: &[u8]) -> (std::process::ExitStatus, Vec<u8>) {
    render_from(Path::new(env!("CARGO_BIN_EXE_devagotchi")), None, input)
}

/// `exe render` with `input` on stdin, run in `cwd` when given.
fn render_from(
    exe: &Path,
    cwd: Option<&Path>,
    input: &[u8],
) -> (std::process::ExitStatus, Vec<u8>) {
    let mut command = Command::new(exe);
    if let Some(cwd) = cwd {
        command.current_dir(cwd);
    }
    let mut child = command
        .arg("render")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(input).unwrap();
    drop(stdin);
    let out = child.wait_with_output().unwrap();
    (out.status, out.stdout)
}

#[test]
fn the_binary_answers_a_probe_job_with_its_version() {
    let mut job = Vec::new();
    frame::write(&mut job, &Job::Probe {}, &[]).unwrap();
    let (status, stdout) = render(&job);
    assert!(status.success(), "{status}");
    let (answer, files) = frame::read::<Answer>(&mut &stdout[..]).unwrap();
    assert!(files.is_empty());
    assert_eq!(
        answer,
        Answer::Probe {
            version: env!("CARGO_PKG_VERSION").into()
        }
    );
}

#[test]
fn the_binary_answers_a_damaged_frame_with_a_refusal_not_a_crash() {
    let (status, stdout) = render(b"not a frame");
    assert!(status.success(), "{status}");
    let (answer, _) = frame::read::<Answer>(&mut &stdout[..]).unwrap();
    assert!(
        matches!(&answer, Answer::Refused { code, .. } if code == "render_failed"),
        "{answer:?}"
    );
}

/// The committed pack, for what the binary must carry.
fn pack() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../services/machines/documents/fonts")
}

/// Whether `haystack` holds `needle` anywhere.
fn holds(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}

/// The base font names a PDF's font dictionaries give, subset tag (`ABCDEF+`) removed.
fn base_fonts(pdf: &[u8]) -> Vec<String> {
    let document = lopdf::Document::load_mem(pdf).unwrap();
    let mut names = Vec::new();
    for object in document.objects.values() {
        let Ok(dictionary) = object.as_dict() else {
            continue;
        };
        if let Ok(name) = dictionary.get(b"BaseFont").and_then(|name| name.as_name()) {
            let name = String::from_utf8_lossy(name).into_owned();
            names.push(
                name.split_once('+')
                    .map_or(name.clone(), |(_, rest)| rest.to_owned()),
            );
        }
    }
    names
}

/// DOC1c: the binary copied alone to an empty directory, and run there with no font
/// directory named, carries a face of every role and sets a PDF in the pack's text and mono
/// faces. (The PDF writer sets no math, since markdown math stays plain text, and the UI role
/// is not a PDF's: those two are proven built in by their bytes.)
#[test]
fn the_binary_alone_in_an_empty_directory_renders_a_pdf_in_the_built_in_fonts() {
    let alone = tempfile::tempdir().unwrap();
    let built = Path::new(env!("CARGO_BIN_EXE_devagotchi"));
    let exe = alone.path().join(built.file_name().unwrap());
    std::fs::copy(built, &exe).unwrap();
    assert_eq!(
        std::fs::read_dir(alone.path()).unwrap().count(),
        1,
        "the binary is alone"
    );

    let binary = std::fs::read(&exe).unwrap();
    for face in [
        "text/LibertinusSerif-Regular.otf",
        "math/LibertinusMath-Regular.otf",
        "mono/DejaVuSansMono.ttf",
        "ui/InterVariable.ttf",
    ] {
        let bytes = std::fs::read(pack().join(face)).unwrap();
        let middle = bytes.len() / 2;
        assert!(
            holds(&binary, &bytes[middle..middle + 64]),
            "{face} is not built into the binary"
        );
    }

    let markdown = "# A heading\n\nBody text, *italic* and **bold**.\n\n```\nlet code = 1;\n```\n";
    let job = Job::PdfWrite {
        title: None,
        author: None,
        images: Vec::new(),
        setup: Setup {
            fonts_dirs: Vec::new(),
            today: Day {
                year: 2026,
                month: 12,
                day: 2,
            },
        },
    };
    let mut input = Vec::new();
    frame::write(&mut input, &job, &[(MARKDOWN, markdown.as_bytes())]).unwrap();
    let (status, stdout) = render_from(&exe, Some(alone.path()), &input);
    assert!(status.success(), "{status}");
    let (answer, files) = frame::read::<Answer>(&mut &stdout[..]).unwrap();
    assert!(matches!(answer, Answer::Written { pages: 1 }), "{answer:?}");
    let (name, pdf) = &files[0];
    assert_eq!(name, DOCUMENT);
    let fonts = base_fonts(pdf);
    for family in [
        "LibertinusSerif-Regular",
        "LibertinusSerif-Italic",
        "LibertinusSerif-Bold",
        "DejaVuSansMono",
    ] {
        assert!(
            fonts.iter().any(|font| font == family),
            "no {family} in {fonts:?}"
        );
    }
}
