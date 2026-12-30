//! Anti-corruption layer for HTML exports, using Cloudflare `lol_html` as a streaming tokenizer.
//! Only text inside `p`, `li` and `td` is read. Script, style and attributes never become evidence.
use bs_kernel::{Error, Utterance};
use lol_html::{element, rewrite_str, text, RewriteStrSettings};
use std::{cell::RefCell, rc::Rc};

fn decode(s: &str) -> String {
    s.replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

/// Extract one utterance per block element; line numbers count blocks in document order.
pub fn parse(source: u16, content: &str) -> Result<Vec<Utterance>, Error> {
    let blocks: Rc<RefCell<Vec<String>>> = Rc::default();
    let (open, body) = (blocks.clone(), blocks.clone());
    let settings = RewriteStrSettings::new()
        .append_element_content_handler(element!("p, li, td", move |_| {
            open.borrow_mut().push(String::new());
            Ok(())
        }))
        .append_element_content_handler(text!("p, li, td", move |t| {
            if let Some(last) = body.borrow_mut().last_mut() {
                last.push_str(t.as_str());
            }
            Ok(())
        }));
    rewrite_str(content, settings)
        .map_err(|e| Error::Malformed(format!("HTML could not be tokenised: {e}")))?;
    let lines: Vec<String> = blocks
        .borrow()
        .iter()
        .map(|b| decode(b).split_whitespace().collect::<Vec<_>>().join(" "))
        .collect();
    if lines.iter().all(String::is_empty) {
        return Err(Error::Malformed(
            "no paragraph, list item or table cell text found".into(),
        ));
    }
    Ok(bs_ingest_text::parse(source, &lines.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_blocks_and_ignores_script() {
        let u = parse(
            0,
            "<script>decided: evil</script><ul><li>10:00 Ana: use <b>R2</b> &amp; D1</li></ul>",
        )
        .unwrap();
        assert_eq!(u.len(), 1);
        assert_eq!(u[0].text, "use R2 & D1");
    }
    #[test]
    fn rejects_html_without_blocks() {
        assert!(parse(0, "<div>loose</div>").is_err());
    }
}
