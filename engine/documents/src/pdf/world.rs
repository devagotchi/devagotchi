//! The Typst `World` a PDF is compiled in: one main source the writer generated, the pack's
//! faces, the inputs (`sys.inputs`) that carry every text run and image, and a date passed
//! in. It serves no file: every `read`, `image` path, `import` or package answers
//! `FileError`, and each such request is remembered so a test can prove none was made. Typst
//! follows symlinks out of a project root (typst issue #5454); this world has no root.

use std::sync::Mutex;

use typst::diag::{FileError, FileResult};
use typst::foundations::{Bytes, Datetime, Dict, Duration};
use typst::syntax::{FileId, Source};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};

/// A day of the calendar, passed in by the caller (this crate reads no clock, pattern D2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Day {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

pub(crate) struct JobWorld {
    library: LazyHash<Library>,
    book: LazyHash<FontBook>,
    fonts: Vec<Font>,
    main: Source,
    today: Option<Datetime>,
    /// Every file Typst asked for: the world serves none.
    asked: Mutex<Vec<FileId>>,
}

impl JobWorld {
    /// A world for `source`, with `inputs` as `sys.inputs` and `faces` (font files' bytes) as
    /// its only fonts.
    pub(crate) fn new(source: String, inputs: Dict, faces: &[Vec<u8>], today: Day) -> Self {
        let fonts: Vec<Font> = faces
            .iter()
            .flat_map(|bytes| Font::iter(Bytes::new(bytes.clone())))
            .collect();
        Self {
            library: LazyHash::new(Library::builder().with_inputs(inputs).build()),
            book: LazyHash::new(FontBook::from_fonts(&fonts)),
            fonts,
            main: Source::detached(source),
            today: Datetime::from_ymd(today.year, today.month, today.day),
            asked: Mutex::new(Vec::new()),
        }
    }

    /// How many files Typst asked this world for (none, for the writer's own markup).
    #[cfg(test)]
    pub(crate) fn files_asked(&self) -> usize {
        self.asked.lock().map_or(usize::MAX, |asked| asked.len())
    }

    fn refuse(&self, id: FileId) -> FileError {
        if let Ok(mut asked) = self.asked.lock() {
            asked.push(id);
        }
        FileError::AccessDenied
    }
}

impl World for JobWorld {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        &self.book
    }

    fn main(&self) -> FileId {
        self.main.id()
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main.id() {
            Ok(self.main.clone())
        } else {
            Err(self.refuse(id))
        }
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        if id == self.main.id() {
            Ok(Bytes::from_string(self.main.text().to_owned()))
        } else {
            Err(self.refuse(id))
        }
    }

    fn font(&self, index: usize) -> Option<Font> {
        self.fonts.get(index).cloned()
    }

    fn today(&self, _offset: Option<Duration>) -> Option<Datetime> {
        self.today
    }
}
