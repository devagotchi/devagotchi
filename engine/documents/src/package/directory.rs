//! The entry count a zip declares, read from its end-of-central-directory record (and the
//! zip64 record it points to) before the central directory is parsed: the directory costs
//! the parser memory per entry, so the count is checked before that memory is spent
//! (APPNOTE 6.3.10, sections 4.3.14 to 4.3.16).

/// End of central directory record: fixed part, then a comment of up to 65,535 bytes.
const EOCD_SIGNATURE: [u8; 4] = [b'P', b'K', 5, 6];
const EOCD_LEN: usize = 22;
const MAX_COMMENT: usize = 65_535;
/// Zip64 end of central directory locator: 20 bytes just before the EOCD.
const LOCATOR_SIGNATURE: [u8; 4] = [b'P', b'K', 6, 7];
const LOCATOR_LEN: usize = 20;
/// Zip64 end of central directory record; the total entry count is at offset 32.
const ZIP64_SIGNATURE: [u8; 4] = [b'P', b'K', 6, 6];
const ZIP64_LEN: usize = 56;

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

fn u64_at(bytes: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(bytes.get(at..at + 8)?.try_into().ok()?))
}

/// The total entry count `bytes` declares, or `None` when it has no readable end record (a
/// truncated or non-zip file). The record is looked for from the end, over at most the
/// fixed part plus the longest comment.
pub(super) fn declared_entries(bytes: &[u8]) -> Option<u64> {
    let last = bytes.len().checked_sub(EOCD_LEN)?;
    let first = last.saturating_sub(MAX_COMMENT);
    let eocd = (first..=last)
        .rev()
        .find(|&at| bytes[at..at + 4] == EOCD_SIGNATURE)?;
    let entries = u16_at(bytes, eocd + 10)?;
    let directory_offset = u32_at(bytes, eocd + 16)?;
    if entries != u16::MAX && directory_offset != u32::MAX {
        return Some(u64::from(entries));
    }
    // A zip64 archive: the locator sits just before the record and names the zip64 record.
    let locator = eocd.checked_sub(LOCATOR_LEN)?;
    if bytes.get(locator..locator + 4)? != LOCATOR_SIGNATURE {
        return Some(u64::from(entries));
    }
    let zip64 = usize::try_from(u64_at(bytes, locator + 8)?).ok()?;
    if zip64.checked_add(ZIP64_LEN)? > bytes.len()
        || bytes.get(zip64..zip64 + 4)? != ZIP64_SIGNATURE
    {
        return None;
    }
    u64_at(bytes, zip64 + 32)
}
