//! The inline markup of the text cells (`<راوي اسم="..." ربط="6215">...</راوي>`), parsed on demand.
//!
//! A cell is parsed as `<_root>cell</_root>`. Each element gets: its number in document order (from 0), its
//! parent's number, its depth (0 for the children of the root), its attributes, its text (descendants included, tags
//! removed), and the offsets of that text, in characters, in the tag-free text of the cell.

use std::collections::BTreeMap;

use thiserror::Error;

/// One element of a cell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    /// Position in document order, from 0.
    pub no: u32,
    /// The enclosing element; `None` for a child of the root.
    pub parent: Option<u32>,
    /// 0 for a child of the root.
    pub depth: u32,
    pub tag: String,
    pub attrs: BTreeMap<String, String>,
    /// Text of the element and its descendants.
    pub text: String,
    /// Offset of the text in characters, in the tag-free text of the cell.
    pub start: u32,
    pub end: u32,
}

impl Element {
    /// `ربط`, trimmed; `None` when absent or blank.
    #[must_use]
    pub fn link(&self) -> Option<&str> {
        self.attrs
            .get("ربط")
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
    }

    /// `نوع`.
    #[must_use]
    pub fn kind(&self) -> Option<&str> {
        self.attrs.get("نوع").map(String::as_str)
    }

    /// `اسم`.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.attrs.get("اسم").map(String::as_str)
    }
}

/// A cell that is not well-formed markup.
#[derive(Debug, Error)]
#[error("markup: {0}")]
pub struct MarkupError(String);

/// Writes literal CRs in text nodes as `&#13;`, so the XML parser does not turn CR LF into LF; tags are left alone
/// (inside a tag a CR stays as it is, which XML reads as a space).
pub(crate) fn protect_cr(cell: &str) -> String {
    if !cell.contains('\r') {
        return cell.to_owned();
    }
    let mut out = String::with_capacity(cell.len() + 8);
    let mut in_tag = false;
    for ch in cell.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ => {}
        }
        if ch == '\r' && !in_tag {
            out.push_str("&#13;");
        } else {
            out.push(ch);
        }
    }
    out
}

/// Parses one cell.
///
/// # Errors
/// [`MarkupError`] when the cell is not well-formed (nothing is returned for it).
pub fn parse(cell: &str) -> Result<Vec<Element>, MarkupError> {
    let xml = format!("<_root>{}</_root>", protect_cr(cell));
    let doc = roxmltree::Document::parse(&xml).map_err(|e| MarkupError(e.to_string()))?;
    let mut out: Vec<Element> = Vec::new();
    // iterative walk: (node, children cursor, my element no, child depth)
    let root = doc.root_element();
    let mut pos: u32 = 0;
    let mut stack: Vec<(roxmltree::Node<'_, '_>, Option<u32>, u32)> = vec![(root, None, 0)];
    // children iterators kept beside the stack
    let mut iters: Vec<roxmltree::Children<'_, '_>> = vec![root.children()];
    while let Some(children) = iters.last_mut() {
        let Some(child) = children.next() else {
            iters.pop();
            let (_, my_no, _) = stack.pop().expect("stack in step with iterators");
            if let Some(no) = my_no {
                let e = &mut out[no as usize];
                e.end = pos;
            }
            continue;
        };
        if child.is_text() {
            let t = child.text().unwrap_or("");
            pos += u32::try_from(t.chars().count())
                .map_err(|_| MarkupError("cell too long".into()))?;
            for (_, my_no, _) in &stack {
                if let Some(no) = my_no {
                    out[*no as usize].text.push_str(t);
                }
            }
        } else if child.is_element() {
            let (_, parent, depth) = stack.last().expect("non-empty");
            let (parent, depth) = (*parent, *depth);
            let no =
                u32::try_from(out.len()).map_err(|_| MarkupError("too many elements".into()))?;
            out.push(Element {
                no,
                parent,
                depth: if parent.is_none() { 0 } else { depth },
                tag: child.tag_name().name().to_owned(),
                attrs: child
                    .attributes()
                    .map(|a| (a.name().to_owned(), a.value().to_owned()))
                    .collect(),
                text: String::new(),
                start: pos,
                end: pos,
            });
            stack.push((child, Some(no), depth + 1));
            iters.push(child.children());
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_has_no_elements() {
        assert!(parse("حَدَّثَنَا عَنْ").unwrap().is_empty());
        assert!(parse("").unwrap().is_empty());
    }

    #[test]
    fn nested_elements_get_numbers_parents_depths_and_offsets() {
        let e = parse("ab<راوي ربط=\" 12 \" اسم=\"x\">cd<آية>efg</آية>h</راوي>ij").unwrap();
        assert_eq!(e.len(), 2);
        assert_eq!(
            (e[0].no, e[0].parent, e[0].depth, e[0].tag.as_str()),
            (0, None, 0, "راوي")
        );
        assert_eq!(e[0].text, "cdefgh");
        assert_eq!((e[0].start, e[0].end), (2, 8));
        assert_eq!(e[0].link(), Some("12"));
        assert_eq!(e[0].name(), Some("x"));
        assert_eq!((e[1].no, e[1].parent, e[1].depth), (1, Some(0), 1));
        assert_eq!(e[1].text, "efg");
        assert_eq!((e[1].start, e[1].end), (4, 7));
    }

    #[test]
    fn entities_are_resolved_in_text_and_attributes() {
        let e = parse("<a t=\"&quot;&lt;\">x &amp; y &#1575;</a>").unwrap();
        assert_eq!(e[0].text, "x & y ا");
        assert_eq!(e[0].attrs["t"], "\"<");
        assert_eq!(e[0].end, 7);
    }

    #[test]
    fn self_closing_elements_are_empty() {
        let e = parse("a<b ربط=\"1\"/>c").unwrap();
        assert_eq!((e[0].start, e[0].end, e[0].text.as_str()), (1, 1, ""));
    }

    #[test]
    fn crlf_survives_in_text() {
        let e = parse("<a>x\r\ny</a>").unwrap();
        assert_eq!(e[0].text, "x\r\ny");
        assert_eq!(e[0].end, 4);
    }

    #[test]
    fn a_blank_link_is_none() {
        let e = parse("<a ربط=\"  \"/>").unwrap();
        assert_eq!(e[0].link(), None);
    }

    #[test]
    fn malformed_markup_is_an_error() {
        assert!(parse("<a>x").is_err());
        assert!(parse("x</b>").is_err());
    }
}
