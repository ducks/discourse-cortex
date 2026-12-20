use scraper::{ElementRef, Html};
fn text(node: ElementRef, out: &mut String) {
    for child in node.children() {
        if let Some(t) = child.value().as_text() {
            out.push_str(t)
        } else if let Some(e) = ElementRef::wrap(child) {
            match e.value().name() {
                "script" | "style" | "aside" | "blockquote" | "iframe" | "object" | "embed" => (),
                "br" => out.push('\n'),
                _ => text(e, out),
            }
        }
    }
}
pub fn paragraphs(raw: &str) -> Vec<String> {
    let doc = Html::parse_fragment(raw);
    doc.root_element()
        .child_elements()
        .filter_map(|e| {
            let mut s = String::new();
            match e.value().name() {
                "p" => text(e, &mut s),
                "pre" | "code" => {
                    s.push_str("    ");
                    text(e, &mut s)
                }
                _ => return None,
            }
            (!s.trim().is_empty()).then_some(s)
        })
        .collect()
}
#[test]
fn blocks() {
    assert_eq!(
        paragraphs("<p>a<br>b &amp; c</p><aside><p>fake</p></aside><pre><code>x</code></pre>"),
        ["a\nb & c", "    x"]
    )
}
