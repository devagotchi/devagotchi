//! The parts every new document has besides its body: content types, relationships, styles
//! (Word's own style names, so Word lists them as its headings), numbering (a bullet list and
//! a numbered list, nine levels each), settings and core properties. Written as WordprocessingML
//! text with every value escaped (`quick-xml`); no part library (the DOC4 spike).

use std::fmt::Write as _;

use super::escape;
use super::image::Format;
use crate::pdf::world::Day;

const DECLARATION: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#;
pub const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const RELATIONSHIPS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const OFFICE_RELATIONSHIPS: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

/// One relationship of the document part.
pub struct Relationship {
    pub id: String,
    pub kind: &'static str,
    pub target: String,
    pub external: bool,
}

/// `[Content_Types].xml`: XML and relationships by extension, each image format used, and
/// the parts by name.
pub fn content_types(formats: &[Format]) -> String {
    let mut out = format!(
        r#"{DECLARATION}<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/>"#
    );
    let mut known: Vec<Format> = Vec::new();
    for format in formats {
        if !known.contains(format) {
            known.push(*format);
            let _ = write!(
                out,
                r#"<Default Extension="{}" ContentType="{}"/>"#,
                format.extension(),
                format.content_type()
            );
        }
    }
    let wordml = "application/vnd.openxmlformats-officedocument.wordprocessingml";
    let _ = write!(
        out,
        r#"<Override PartName="/word/document.xml" ContentType="{wordml}.document.main+xml"/><Override PartName="/word/styles.xml" ContentType="{wordml}.styles+xml"/><Override PartName="/word/numbering.xml" ContentType="{wordml}.numbering+xml"/><Override PartName="/word/settings.xml" ContentType="{wordml}.settings+xml"/><Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/></Types>"#
    );
    out
}

/// `_rels/.rels`: the main document and the core properties.
pub fn package_relationships() -> String {
    format!(
        r#"{DECLARATION}<Relationships xmlns="{RELATIONSHIPS}"><Relationship Id="rId1" Type="{OFFICE_RELATIONSHIPS}/officeDocument" Target="word/document.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="docProps/core.xml"/></Relationships>"#
    )
}

/// The relationships the document part always has: its styles, numbering and settings.
pub fn fixed_relationships() -> Vec<Relationship> {
    ["styles", "numbering", "settings"]
        .into_iter()
        .enumerate()
        .map(|(n, kind)| Relationship {
            id: format!("rId{}", n + 1),
            kind,
            target: format!("{kind}.xml"),
            external: false,
        })
        .collect()
}

/// `word/_rels/document.xml.rels`.
pub fn document_relationships(relationships: &[Relationship]) -> String {
    let mut out = format!(r#"{DECLARATION}<Relationships xmlns="{RELATIONSHIPS}">"#);
    for relationship in relationships {
        let _ = write!(
            out,
            r#"<Relationship Id="{}" Type="{OFFICE_RELATIONSHIPS}/{}" Target="{}"{}/>"#,
            relationship.id,
            relationship.kind,
            escape(&relationship.target),
            if relationship.external {
                r#" TargetMode="External""#
            } else {
                ""
            }
        );
    }
    out.push_str("</Relationships>");
    out
}

/// `docProps/core.xml`: the title and author asked for, created and modified `today`.
pub fn core(title: Option<&str>, author: Option<&str>, today: Day) -> String {
    let mut out = format!(
        r#"{DECLARATION}<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:dcterms="http://purl.org/dc/terms/" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">"#
    );
    if let Some(title) = title {
        let _ = write!(out, "<dc:title>{}</dc:title>", escape(title));
    }
    if let Some(author) = author {
        let _ = write!(out, "<dc:creator>{}</dc:creator>", escape(author));
    }
    let date = format!(
        "{:04}-{:02}-{:02}T00:00:00Z",
        today.year, today.month, today.day
    );
    let _ = write!(
        out,
        r#"<dcterms:created xsi:type="dcterms:W3CDTF">{date}</dcterms:created><dcterms:modified xsi:type="dcterms:W3CDTF">{date}</dcterms:modified></cp:coreProperties>"#
    );
    out
}

/// `word/settings.xml`: Word's current compatibility, so Word opens it in its own mode.
pub fn settings() -> String {
    format!(
        r#"{DECLARATION}<w:settings xmlns:w="{W}"><w:defaultTabStop w:val="708"/><w:characterSpacingControl w:val="doNotCompress"/><w:compat><w:compatSetting w:name="compatibilityMode" w:uri="http://schemas.microsoft.com/office/word" w:val="15"/></w:compat></w:settings>"#
    )
}

/// A paragraph style.
fn paragraph_style(out: &mut String, id: &str, name: &str, ppr: &str, rpr: &str) {
    let _ = write!(
        out,
        r#"<w:style w:type="paragraph" w:styleId="{id}"><w:name w:val="{name}"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:qFormat/><w:pPr>{ppr}</w:pPr><w:rPr>{rpr}</w:rPr></w:style>"#
    );
}

/// `word/styles.xml`: Normal and Word's built-in names for headings 1 to 6, list paragraph,
/// quote, code, hyperlink and table grid.
pub fn styles() -> String {
    let mut out = format!(
        r#"{DECLARATION}<w:styles xmlns:w="{W}"><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii="Calibri" w:hAnsi="Calibri" w:eastAsia="Calibri" w:cs="Calibri"/><w:sz w:val="22"/><w:szCs w:val="22"/><w:lang w:val="en-US"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:after="160" w:line="259" w:lineRule="auto"/></w:pPr></w:pPrDefault></w:docDefaults><w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/><w:qFormat/></w:style><w:style w:type="character" w:default="1" w:styleId="DefaultParagraphFont"><w:name w:val="Default Paragraph Font"/><w:uiPriority w:val="1"/><w:semiHidden/></w:style><w:style w:type="table" w:default="1" w:styleId="TableNormal"><w:name w:val="Normal Table"/><w:semiHidden/><w:tblPr><w:tblInd w:w="0" w:type="dxa"/><w:tblCellMar><w:top w:w="0" w:type="dxa"/><w:left w:w="108" w:type="dxa"/><w:bottom w:w="0" w:type="dxa"/><w:right w:w="108" w:type="dxa"/></w:tblCellMar></w:tblPr></w:style>"#
    );
    for (level, size) in [(1u8, 32u8), (2, 28), (3, 26), (4, 24), (5, 22), (6, 22)] {
        paragraph_style(
            &mut out,
            &format!("Heading{level}"),
            &format!("heading {level}"),
            &format!(
                r#"<w:keepNext/><w:keepLines/><w:spacing w:before="240" w:after="80"/><w:outlineLvl w:val="{}"/>"#,
                level - 1
            ),
            &format!(r#"<w:b/><w:bCs/><w:sz w:val="{size}"/><w:szCs w:val="{size}"/>"#),
        );
    }
    paragraph_style(
        &mut out,
        "ListParagraph",
        "List Paragraph",
        r#"<w:spacing w:after="60"/><w:ind w:left="720"/><w:contextualSpacing/>"#,
        "",
    );
    paragraph_style(
        &mut out,
        "Quote",
        "Quote",
        r#"<w:ind w:left="720" w:right="720"/>"#,
        r#"<w:i/><w:iCs/><w:color w:val="404040"/>"#,
    );
    paragraph_style(
        &mut out,
        "Code",
        "Code",
        r#"<w:shd w:val="clear" w:color="auto" w:fill="F2F2F2"/><w:spacing w:after="160" w:line="240" w:lineRule="auto"/>"#,
        r#"<w:rFonts w:ascii="Consolas" w:hAnsi="Consolas" w:cs="Consolas"/><w:sz w:val="20"/><w:szCs w:val="20"/>"#,
    );
    out.push_str(r#"<w:style w:type="character" w:styleId="CodeChar"><w:name w:val="Code Char"/><w:basedOn w:val="DefaultParagraphFont"/><w:rPr><w:rFonts w:ascii="Consolas" w:hAnsi="Consolas" w:cs="Consolas"/><w:sz w:val="20"/><w:szCs w:val="20"/><w:shd w:val="clear" w:color="auto" w:fill="F2F2F2"/></w:rPr></w:style><w:style w:type="character" w:styleId="Hyperlink"><w:name w:val="Hyperlink"/><w:basedOn w:val="DefaultParagraphFont"/><w:rPr><w:color w:val="0563C1"/><w:u w:val="single"/></w:rPr></w:style><w:style w:type="table" w:styleId="TableGrid"><w:name w:val="Table Grid"/><w:basedOn w:val="TableNormal"/><w:pPr><w:spacing w:after="0" w:line="240" w:lineRule="auto"/></w:pPr><w:tblPr><w:tblBorders><w:top w:val="single" w:sz="4" w:space="0" w:color="auto"/><w:left w:val="single" w:sz="4" w:space="0" w:color="auto"/><w:bottom w:val="single" w:sz="4" w:space="0" w:color="auto"/><w:right w:val="single" w:sz="4" w:space="0" w:color="auto"/><w:insideH w:val="single" w:sz="4" w:space="0" w:color="auto"/><w:insideV w:val="single" w:sz="4" w:space="0" w:color="auto"/></w:tblBorders></w:tblPr></w:style></w:styles>"#);
    out
}

/// The abstract numbering of bullets (0) and of numbers (1).
pub const BULLETS: u32 = 0;
pub const NUMBERS: u32 = 1;

/// One numbering instance a list uses: which abstract numbering, the level it starts at, and
/// the number it starts from.
pub struct Numbering {
    pub abstract_id: u32,
    pub level: u8,
    pub start: u64,
}

/// `word/numbering.xml`: bullets and numbers, nine levels each, then a numbering instance per
/// list (`w:numId` n + 1), a numbered list's starting with its first number.
pub fn numbering(lists: &[Numbering]) -> String {
    let mut out = format!(r#"{DECLARATION}<w:numbering xmlns:w="{W}">"#);
    for abstract_id in [BULLETS, NUMBERS] {
        let _ = write!(
            out,
            r#"<w:abstractNum w:abstractNumId="{abstract_id}"><w:multiLevelType w:val="hybridMultilevel"/>"#
        );
        for level in 0..9u32 {
            let (format, text) = if abstract_id == BULLETS {
                (
                    "bullet",
                    ["\u{2022}", "\u{25E6}", "\u{25AA}"][level as usize % 3].to_owned(),
                )
            } else {
                ("decimal", format!("%{}.", level + 1))
            };
            let _ = write!(
                out,
                r#"<w:lvl w:ilvl="{level}"><w:start w:val="1"/><w:numFmt w:val="{format}"/><w:lvlText w:val="{text}"/><w:lvlJc w:val="left"/><w:pPr><w:ind w:left="{}" w:hanging="360"/></w:pPr></w:lvl>"#,
                720 * (level + 1)
            );
        }
        out.push_str("</w:abstractNum>");
    }
    for (n, list) in lists.iter().enumerate() {
        let _ = write!(
            out,
            r#"<w:num w:numId="{}"><w:abstractNumId w:val="{}"/>"#,
            n + 1,
            list.abstract_id
        );
        if list.abstract_id == NUMBERS {
            let _ = write!(
                out,
                r#"<w:lvlOverride w:ilvl="{}"><w:startOverride w:val="{}"/></w:lvlOverride>"#,
                list.level, list.start
            );
        }
        out.push_str("</w:num>");
    }
    out.push_str("</w:numbering>");
    out
}
