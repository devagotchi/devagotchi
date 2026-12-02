//! What each surface's tools send of the broker's answers (token economy, TOK4): `concise` by
//! default, `full` on request (`devagotchi_contracts::AnswerDetail`), and every answer that was
//! cut says how much more there is and how to read it or narrow the call. The same on both
//! surfaces: the adapter's tools and the hub's call these.

use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use devagotchi_contracts::{
    AnswerDetail, FileContent, FileListing, OutputFrame, OutputPage, OutputRead, SearchMatch,
    SearchPage, SearchResults,
};

/// A frame's base64 left out when its text is exactly its bytes.
fn frame(mut frame: OutputFrame) -> OutputFrame {
    let same = BASE64
        .decode(&frame.bytes_base64)
        .is_ok_and(|bytes| bytes == frame.text.as_bytes());
    if same {
        frame.bytes_base64.clear();
    }
    frame
}

/// `operation_read`'s answer: concise leaves out the job record and each frame's base64 where
/// its text is the same bytes.
pub fn output(page: OutputPage, detail: AnswerDetail) -> OutputRead {
    let concise = detail.is_concise();
    let next = page.has_more.then(|| {
        format!(
            "{} more frames were written than this page holds: read on with cursor {}, or a larger max_bytes",
            page.latest_sequence.saturating_sub(page.next_cursor),
            page.next_cursor
        )
    });
    OutputRead {
        operation_id: page.operation_id,
        frames: if concise {
            page.frames.into_iter().map(frame).collect()
        } else {
            page.frames
        },
        next_cursor: page.next_cursor,
        gap: page.gap,
        earliest_retained_sequence: page.earliest_retained_sequence,
        latest_sequence: page.latest_sequence,
        has_more: page.has_more,
        operation: (!concise).then_some(page.operation),
        next,
    }
}

/// `list_directory`'s answer: concise leaves out modified times; a listing cut short says how
/// to go on and how to narrow.
pub fn listing(mut listing: FileListing, detail: AnswerDetail) -> FileListing {
    if detail.is_concise() {
        for entry in &mut listing.entries {
            entry.modified_ms = None;
        }
    }
    if let Some(cursor) = listing.next_cursor.as_deref().filter(|_| listing.truncated) {
        listing.next = Some(format!(
            "More entries than these {}: pass cursor {cursor:?} for the next page, or list a subdirectory, or a smaller depth",
            listing.entries.len()
        ));
    }
    listing
}

/// Matches with each file named once for its run of matches (concise): a match with no `path`
/// is in the file of the match before it.
pub fn matches(matches: &mut [SearchMatch], detail: AnswerDetail) {
    if !detail.is_concise() {
        return;
    }
    let mut last: Option<String> = None;
    for found in matches {
        if found.line.is_some() && last.as_deref() == Some(found.path.as_str()) {
            found.path.clear();
        } else {
            last = Some(found.path.clone());
        }
    }
}

/// `search_files`' answer, concise as asked; a page that is not the whole search says how to
/// go on and how to narrow.
pub fn search(mut page: SearchPage, detail: AnswerDetail) -> SearchPage {
    matches(&mut page.matches, detail);
    if let Some(cursor) = page.next_cursor.as_deref().filter(|_| !page.complete) {
        page.next = Some(format!(
            "The search goes on past these {} matches: pass cursor {cursor:?} with the same inputs for more, or narrow it with glob, a deeper path or a longer pattern",
            page.matches.len()
        ));
    }
    page
}

/// `search_start`'s and `search_read`'s answer, concise as asked; one that holds fewer matches
/// than were found says how many are left and where to read them.
pub fn results(mut results: SearchResults, detail: AnswerDetail) -> SearchResults {
    matches(&mut results.matches, detail);
    let left = results.found.saturating_sub(results.next_offset);
    if left > 0 {
        results.next = Some(format!(
            "{left} more matches found so far: search_read from offset {}, or a larger page_size",
            results.next_offset
        ));
    }
    results
}

/// A file read for a batch (`read_multiple_files`), concise as asked: no modified time and no
/// file identity, which only joins pages read in turn.
pub fn batch_file(mut content: FileContent, detail: AnswerDetail) -> FileContent {
    if detail.is_concise() {
        content.modified_ms = None;
        content.identity = None;
    }
    content
}

/// What is left of a file after `content`, and how to read it; `None` when it was all read.
pub fn file_next(content: &FileContent) -> Option<String> {
    if content.eof {
        return None;
    }
    let more = content.size.saturating_sub(content.next_offset);
    Some(match content.next_line {
        Some(line) => format!(
            "{more} more bytes: read on with start_line {line} and offset {}, or narrow with start_line and line_count",
            content.next_offset
        ),
        None => format!(
            "{more} more bytes: read on with offset {}, or a part by lines with start_line and line_count",
            content.next_offset
        ),
    })
}

#[cfg(test)]
mod tests;
