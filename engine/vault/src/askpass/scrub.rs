//! A value taken out of a stream of bytes as it passes, wherever the reads split it: every whole
//! occurrence becomes `[removed]`, and the bytes that could still be the start of one are held
//! back until the next read says, or the stream ends.

/// What a removed value is replaced with (the setup run's scrubber says the same).
pub const REMOVED: &[u8] = b"[removed]";

/// The scrubber of one value.
pub struct Scrubber {
    value: zeroize::Zeroizing<Vec<u8>>,
    held: Vec<u8>,
}

impl Scrubber {
    pub fn new(value: &str) -> Self {
        Self {
            value: zeroize::Zeroizing::new(value.as_bytes().to_vec()),
            held: Vec::new(),
        }
    }

    /// `bytes` read next: what may be passed on now.
    pub fn push(&mut self, bytes: &[u8]) -> Vec<u8> {
        self.held.extend_from_slice(bytes);
        let n = self.value.len();
        if n == 0 {
            return std::mem::take(&mut self.held);
        }
        let replaced = replace(&self.held, &self.value);
        // An occurrence that begins before the last n-1 bytes is whole within them, so replaced.
        let keep = (n - 1).min(replaced.len());
        let cut = replaced.len() - keep;
        self.held = replaced[cut..].to_vec();
        replaced[..cut].to_vec()
    }

    /// The stream ended: the rest.
    pub fn finish(&mut self) -> Vec<u8> {
        let rest = std::mem::take(&mut self.held);
        if self.value.is_empty() {
            rest
        } else {
            replace(&rest, &self.value)
        }
    }
}

fn replace(haystack: &[u8], needle: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(haystack.len());
    let mut at = 0;
    while at < haystack.len() {
        if haystack[at..].starts_with(needle) {
            out.extend_from_slice(REMOVED);
            at += needle.len();
        } else {
            out.push(haystack[at]);
            at += 1;
        }
    }
    out
}
