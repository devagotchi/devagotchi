//! `read_file` and `get_file_info` on a PDF, a workbook and a Word document through the broker
//! and its real render child (the documents plan's DOC7), and on a text file as before.

use devagotchi_contracts::{DocumentShown, MAX_VISUAL_TOKENS, ReadAs, ShownAs, visual_tokens};

use super::*;

fn file_read(path: &str, read_as: ReadAs) -> RequestBody {
    let input = serde_json::json!({"path": path, "as": read_as});
    RequestBody::FileRead(serde_json::from_value(input).unwrap())
}

async fn shown_of(broker: &Broker, path: &str, read_as: ReadAs) -> DocumentShown {
    match broker.handle(file_read(path, read_as)).await.unwrap() {
        ResponseBody::Shown(shown) => shown,
        other => panic!("{}", other.kind()),
    }
}

#[tokio::test]
async fn read_file_shows_each_document_and_get_file_info_counts_what_it_holds() {
    let directory = tempfile::tempdir().unwrap();
    let workspace = dunce::canonicalize(directory.path()).unwrap();
    let broker = broker(&workspace);
    std::fs::write(workspace.join("rows.csv"), "id,name\n1,x\n").unwrap();
    std::fs::write(workspace.join("notes.txt"), "plain\n").unwrap();
    let markdown = "# Report\n\nThe committee met on Tuesday.\n";
    let made: [serde_json::Value; 3] = [
        serde_json::json!({"PdfWrite": {"path": "a.pdf", "markdown": markdown}}),
        serde_json::json!({"XlsxWrite": {"path": "a.xlsx", "source_path": "rows.csv"}}),
        serde_json::json!({"DocxWrite": {"path": "a.docx", "markdown": markdown}}),
    ];
    for request in made {
        let (kind, input) = request.as_object().unwrap().iter().next().unwrap();
        let request = match kind.as_str() {
            "PdfWrite" => RequestBody::PdfWrite(serde_json::from_value(input.clone()).unwrap()),
            "XlsxWrite" => RequestBody::XlsxWrite(serde_json::from_value(input.clone()).unwrap()),
            _ => RequestBody::DocxWrite(serde_json::from_value(input.clone()).unwrap()),
        };
        written(broker.handle(request).await.unwrap());
    }
    let pdf = shown_of(&broker, "a.pdf", ReadAs::Auto).await;
    assert_eq!((pdf.total, pdf.parts[0].shown_as), (1, ShownAs::Text));
    assert!(squeezed(pdf.parts[0].text.as_deref().unwrap()).contains("committee met"));
    let drawn = shown_of(&broker, "a.pdf", ReadAs::Images).await;
    let image = drawn.parts[0].image.as_ref().unwrap();
    assert!(!image.data.is_empty());
    assert_eq!(drawn.tokens, visual_tokens(image.width, image.height));
    assert!(drawn.tokens <= MAX_VISUAL_TOKENS && pdf.tokens < drawn.tokens);
    let book = shown_of(&broker, "a.xlsx", ReadAs::Auto).await;
    assert_eq!(book.parts[0].shown_as, ShownAs::Rows);
    assert_eq!(book.parts[0].text.as_deref(), Some("id,name\n1,x"));
    let word = shown_of(&broker, "a.docx", ReadAs::Auto).await;
    assert_eq!(word.parts[0].shown_as, ShownAs::Outline);
    assert!(
        word.parts[0]
            .text
            .as_deref()
            .unwrap()
            .starts_with("0 heading/Heading1: Report\n")
    );
    let text = shown_of(&broker, "a.docx", ReadAs::Text).await;
    assert!(
        text.parts[0]
            .text
            .as_deref()
            .unwrap()
            .starts_with("# Report\n")
    );
    assert_eq!(text.parts[0].tokens, text.tokens);
    let images = broker.handle(file_read("a.xlsx", ReadAs::Images)).await;
    assert_eq!(images.unwrap_err().code, "invalid_request");
    let mut facts = Vec::new();
    for path in ["a.pdf", "a.xlsx", "a.docx"] {
        let input = serde_json::json!({"path": path});
        match broker
            .handle(RequestBody::FileInfo(
                serde_json::from_value(input).unwrap(),
            ))
            .await
            .unwrap()
        {
            ResponseBody::Info(info) => facts.push(info.document.unwrap()),
            other => panic!("{}", other.kind()),
        }
    }
    assert_eq!(facts[0].pages, Some(1));
    assert_eq!((facts[1].sheets[0].rows, facts[1].sheets[0].cols), (2, 2));
    assert_eq!((facts[2].paragraphs, facts[2].tables), (Some(2), Some(0)));
    // Any other file reads as it always did.
    match broker
        .handle(file_read("notes.txt", ReadAs::Auto))
        .await
        .unwrap()
    {
        ResponseBody::File(content) => assert_eq!(content.text.as_deref(), Some("plain\n")),
        other => panic!("{}", other.kind()),
    }
}
