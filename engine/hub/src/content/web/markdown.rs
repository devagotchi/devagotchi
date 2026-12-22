//! An item's body: a small, strict Markdown, drawn by the hub. Blocks are separated by blank lines:
//!
//! ```text
//! ## Heading, ### Heading, #### Heading   (the page's title is its one h1)
//! A paragraph, with the site's inline markup (`site::text`): **strong**, *emphasis*, `code`,
//! [a link](https://…), and placeholders such as {product}.
//! - a list item; 1. a numbered item (two spaces indent a continuation line)
//! > a quote, or a note
//! | Head | Head |   a table: a head row, a |---| row, then rows
//! ```sh            a code block, shown exactly as written
//! ![What it shows](picture.png)   one of the site's pictures, on a line of its own
//! ---              a rule
//! ```
//!
//! Nothing a writer types becomes HTML of its own: text is escaped, links pass the site's link
//! rule, and a picture is only ever one the site serves, so a body can add no script, style or
//! other origin to a page. A problem (an unclosed code block, a picture the site does not have) is
//! recorded on a checking `Ctx` and drawn around otherwise.

use crate::site::Ctx;
use crate::site::text::{attr, escape_text};

/// A body drawn: its HTML and its headings (id and words), for a page's contents.
pub struct Drawn {
    pub html: String,
    pub headings: Vec<(String, String)>,
}

/// The site's pictures a body shows (`![…](name)` lines).
pub fn pictures_in(body: &str) -> Vec<String> {
    body.lines()
        .filter_map(|line| picture(line.trim()))
        .map(|(_, name)| name.to_string())
        .collect()
}

/// `![alt](name)` on a line of its own.
fn picture(line: &str) -> Option<(&str, &str)> {
    let rest = line.strip_prefix("![")?;
    let (alt, rest) = rest.split_once("](")?;
    let name = rest.strip_suffix(')')?;
    (!name.contains([' ', '(', ')'])).then_some((alt, name))
}

fn heading(line: &str) -> Option<(usize, &str)> {
    let level = line.bytes().take_while(|b| *b == b'#').count();
    if (1..=4).contains(&level) && line.as_bytes().get(level) == Some(&b' ') {
        Some((level, line[level + 1..].trim()))
    } else {
        None
    }
}

fn numbered(line: &str) -> Option<&str> {
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    (digits > 0 && line[digits..].starts_with(". ")).then(|| &line[digits + 2..])
}

fn separator(line: &str) -> bool {
    let line = line.trim();
    line.starts_with('|')
        && line.contains('-')
        && line.chars().all(|c| matches!(c, '|' | '-' | ':' | ' '))
}

fn cells(line: &str) -> Vec<&str> {
    let line = line.trim();
    let line = line.strip_prefix('|').unwrap_or(line);
    let line = line.strip_suffix('|').unwrap_or(line);
    line.split('|').map(str::trim).collect()
}

/// A heading's id: its words, lowercase, joined by `-`, unique on the page.
fn anchor(words: &str, taken: &[(String, String)]) -> String {
    let mut id = String::new();
    for c in words.chars() {
        if c.is_alphanumeric() {
            id.extend(c.to_lowercase());
        } else if !id.ends_with('-') && !id.is_empty() {
            id.push('-');
        }
    }
    let base = id.trim_end_matches('-').to_string();
    let base = if base.is_empty() { "part".into() } else { base };
    let mut id = base.clone();
    let mut n = 2;
    while taken.iter().any(|(seen, _)| *seen == id) || id == "steps" || id.starts_with("step-") {
        id = format!("{base}-{n}");
        n += 1;
    }
    id
}

/// Whether a line starts a block of its own, so a paragraph stops before it.
fn starts_block(line: &str) -> bool {
    heading(line).is_some()
        || line.starts_with("```")
        || line.starts_with("- ")
        || line.starts_with("> ")
        || line == "---"
        || numbered(line).is_some()
        || picture(line).is_some()
}

/// `body` as HTML, drawn with `ctx` (the site, and the placeholders the page fills).
pub fn render(ctx: &Ctx, body: &str) -> Drawn {
    let body = body.replace("\r\n", "\n");
    let lines: Vec<&str> = body.lines().collect();
    let mut out = String::new();
    let mut headings = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i].trim_end();
        let trimmed = line.trim();
        if trimmed.is_empty() {
            i += 1;
        } else if let Some(fence) = trimmed.strip_prefix("```") {
            let language: String = fence
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
                .collect();
            let mut code = Vec::new();
            i += 1;
            let mut closed = false;
            while i < lines.len() {
                if lines[i].trim() == "```" {
                    closed = true;
                    i += 1;
                    break;
                }
                code.push(lines[i]);
                i += 1;
            }
            if !closed {
                ctx.problem("a ``` code block is not closed: end it with a line of ```");
            }
            let class = if language.is_empty() {
                String::new()
            } else {
                format!(" class=\"language-{language}\"")
            };
            out.push_str(&format!(
                "<pre tabindex=\"0\"><code{class}>{}</code></pre>",
                escape_text(&code.join("\n"))
            ));
        } else if let Some((level, words)) = heading(trimmed) {
            let tag = match level {
                1 | 2 => 2,
                other => other,
            };
            let id = anchor(&ctx.plain(words), &headings);
            out.push_str(&format!(
                "<h{tag} id=\"{}\">{}</h{tag}>",
                attr(&id),
                ctx.inline(words)
            ));
            if tag == 2 {
                headings.push((id, ctx.plain(words)));
            }
            i += 1;
        } else if let Some((alt, name)) = picture(trimmed) {
            figure(ctx, alt, name, &mut out);
            i += 1;
        } else if trimmed == "---" {
            out.push_str("<hr>");
            i += 1;
        } else if trimmed.starts_with("> ") {
            let mut text = Vec::new();
            while i < lines.len() {
                match lines[i].trim().strip_prefix("> ") {
                    Some(rest) => text.push(rest.trim()),
                    None if lines[i].trim() == ">" => text.push(""),
                    None => break,
                }
                i += 1;
            }
            out.push_str("<blockquote>");
            for paragraph in text.split(|line| line.is_empty()) {
                if !paragraph.is_empty() {
                    out.push_str(&format!("<p>{}</p>", ctx.inline(&paragraph.join(" "))));
                }
            }
            out.push_str("</blockquote>");
        } else if trimmed.starts_with("- ") || numbered(trimmed).is_some() {
            i = list(ctx, &lines, i, &mut out);
        } else if trimmed.starts_with('|') && lines.get(i + 1).is_some_and(|l| separator(l)) {
            i = table(ctx, &lines, i, &mut out);
        } else {
            let mut text = String::new();
            while i < lines.len() {
                let line = lines[i].trim();
                if line.is_empty() || (!text.is_empty() && starts_block(line)) {
                    break;
                }
                if !text.is_empty() {
                    text.push(' ');
                }
                text.push_str(line);
                i += 1;
            }
            out.push_str(&format!("<p>{}</p>", ctx.inline(&text)));
        }
    }
    Drawn {
        html: out,
        headings,
    }
}

/// One of the site's pictures, at its own size so nothing moves when it arrives.
pub fn figure(ctx: &Ctx, alt: &str, name: &str, out: &mut String) {
    let Some(asset) = ctx
        .site
        .assets
        .get(name)
        .filter(|a| a.mime.starts_with("image/"))
    else {
        ctx.problem(format!(
            "![{alt}]({name}): {name} is not one of the site's pictures"
        ));
        return;
    };
    let size = asset
        .png_size()
        .map(|(width, height)| format!(" width=\"{width}\" height=\"{height}\""))
        .unwrap_or_default();
    out.push_str(&format!(
        "<figure><img src=\"{}\" alt=\"{}\"{size} loading=\"lazy\" decoding=\"async\"></figure>",
        attr(&asset.url()),
        attr(&ctx.plain(alt))
    ));
}

fn list(ctx: &Ctx, lines: &[&str], mut i: usize, out: &mut String) -> usize {
    let ordered = numbered(lines[i].trim()).is_some();
    let mut items: Vec<String> = Vec::new();
    while i < lines.len() {
        let line = lines[i].trim_end();
        let item = if ordered {
            numbered(line.trim_start())
        } else {
            line.trim_start().strip_prefix("- ")
        };
        match item {
            Some(text) if !line.starts_with("  ") => items.push(text.trim().to_string()),
            _ if line.starts_with("  ") && !line.trim().is_empty() && !items.is_empty() => {
                let last = items.last_mut().expect("an item");
                last.push(' ');
                last.push_str(line.trim());
            }
            _ => break,
        }
        i += 1;
    }
    let tag = if ordered { "ol" } else { "ul" };
    out.push_str(&format!("<{tag}>"));
    for item in items {
        out.push_str(&format!("<li>{}</li>", ctx.inline(&item)));
    }
    out.push_str(&format!("</{tag}>"));
    i
}

fn table(ctx: &Ctx, lines: &[&str], mut i: usize, out: &mut String) -> usize {
    out.push_str("<div class=\"table\" tabindex=\"0\"><table><thead><tr>");
    for cell in cells(lines[i]) {
        out.push_str(&format!("<th scope=\"col\">{}</th>", ctx.inline(cell)));
    }
    out.push_str("</tr></thead><tbody>");
    i += 2;
    while i < lines.len() && lines[i].trim_start().starts_with('|') {
        out.push_str("<tr>");
        for cell in cells(lines[i]) {
            out.push_str(&format!("<td>{}</td>", ctx.inline(cell)));
        }
        out.push_str("</tr>");
        i += 1;
    }
    out.push_str("</tbody></table></div>");
    i
}
