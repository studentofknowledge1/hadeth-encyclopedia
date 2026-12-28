//! Test support: an attribute condition on a text cell, `Attributes(tag,name="pattern"[&name="pattern"…])`,
//! read by a bounded parse of the markup. The full-data test compares the markup index with it (the app answers from
//! the index only).
//!
//! A pattern is compared with the whole raw attribute value; `*` stands for any characters. `ربط="N"` therefore
//! matches the bare number only and `ربط="* N *"` an item of a space-padded list, as the index tables keep them
//! apart.

use thiserror::Error;

use talib_core::markup::{self, Element, MarkupError};

/// A condition that cannot be read.
#[derive(Debug, Error, PartialEq, Eq)]
#[error("attribute condition: {0}")]
pub struct QueryError(String);

fn bad<T>(msg: impl Into<String>) -> Result<T, QueryError> {
    Err(QueryError(msg.into()))
}

/// `Attributes(tag, name="pattern" & …)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttrQuery {
    pub tag: String,
    /// `(attribute, pattern)`; all must hold on the same element.
    pub conditions: Vec<(String, String)>,
}

/// The text between the outer parentheses of `name(…)`, and what follows the closing one.
fn call<'a>(s: &'a str, name: &str) -> Result<(&'a str, &'a str), QueryError> {
    let s = s.trim();
    let rest = s
        .strip_prefix(name)
        .and_then(|r| r.trim_start().strip_prefix('('))
        .ok_or_else(|| QueryError(format!("expected {name}(")))?;
    let mut depth = 1;
    let mut quote: Option<char> = None;
    for (i, ch) in rest.char_indices() {
        match (quote, ch) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(ch),
            (None, '(') => depth += 1,
            (None, ')') => {
                depth -= 1;
                if depth == 0 {
                    return Ok((&rest[..i], &rest[i + 1..]));
                }
            }
            _ => {}
        }
    }
    bad("unbalanced parentheses")
}

fn conditions(s: &str) -> Result<Vec<(String, String)>, QueryError> {
    let mut out = Vec::new();
    for part in s.split('&').map(str::trim).filter(|p| !p.is_empty()) {
        let (name, value) = part
            .split_once('=')
            .ok_or_else(|| QueryError(format!("no = in {part}")))?;
        let value = value.trim();
        let value = value
            .strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
            .ok_or_else(|| QueryError(format!("the value of {name} is not quoted")))?;
        out.push((name.trim().to_owned(), value.to_owned()));
    }
    Ok(out)
}

impl AttrQuery {
    /// Reads `Attributes(tag,name="pattern"&…)`.
    ///
    /// # Errors
    /// [`QueryError`] when the text is not of that form.
    pub fn parse(s: &str) -> Result<Self, QueryError> {
        let (inner, rest) = call(s, "Attributes")?;
        if !rest.trim().is_empty() {
            return bad(format!("text after the condition: {rest}"));
        }
        Self::from_args(inner)
    }

    fn from_args(inner: &str) -> Result<Self, QueryError> {
        let (tag, conds) = inner.split_once(',').unwrap_or((inner, ""));
        if tag.trim().is_empty() {
            return bad("no element name");
        }
        Ok(Self {
            tag: tag.trim().to_owned(),
            conditions: conditions(conds)?,
        })
    }

    /// Whether the element satisfies every condition (an absent attribute never does).
    #[must_use]
    pub fn matches_element(&self, e: &Element) -> bool {
        e.tag == self.tag
            && self
                .conditions
                .iter()
                .all(|(name, pattern)| e.attrs.get(name).is_some_and(|v| glob(pattern, v)))
    }

    /// Whether some element of the parsed cell satisfies the condition.
    #[must_use]
    pub fn matches(&self, elements: &[Element]) -> bool {
        elements.iter().any(|e| self.matches_element(e))
    }

    /// Parses a cell and asks [`AttrQuery::matches`].
    ///
    /// # Errors
    /// [`MarkupError`] when the cell is not well-formed.
    pub fn matches_cell(&self, cell: &str) -> Result<bool, MarkupError> {
        if !cell.contains('<') {
            return Ok(false);
        }
        Ok(self.matches(&markup::parse(cell)?))
    }
}

/// `*` matches any characters.
fn glob(pattern: &str, value: &str) -> bool {
    glob_by(pattern, value)
}

fn glob_by(pattern: &str, value: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let v: Vec<char> = value.chars().collect();
    // dp over (pattern position, value position)
    let mut reach = vec![false; v.len() + 1];
    reach[0] = true;
    for &pc in &p {
        let mut next = vec![false; v.len() + 1];
        if pc == '*' {
            let mut any = false;
            for i in 0..=v.len() {
                any |= reach[i];
                next[i] = any;
            }
        } else {
            for i in 0..v.len() {
                if reach[i] && pc == v[i] {
                    next[i + 1] = true;
                }
            }
        }
        reach = next;
    }
    reach[v.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    const CELL: &str = r#"<رقم_حديث نوع="طبعة_ثانية">405 </رقم_حديث><راوي ربط="3919">س</راوي><مصطلح_صيغ ربط=" 110 54 ">ح</مصطلح_صيغ><متن نوع="قدسي" ربط="7">ن</متن>"#;

    fn q(s: &str) -> AttrQuery {
        AttrQuery::parse(s).unwrap()
    }

    #[test]
    fn a_bare_link_matches_the_bare_value_and_not_a_list() {
        assert!(
            q(r#"Attributes(راوي,ربط="3919")"#)
                .matches_cell(CELL)
                .unwrap()
        );
        assert!(
            !q(r#"Attributes(راوي,ربط="39")"#)
                .matches_cell(CELL)
                .unwrap()
        );
        assert!(
            !q(r#"Attributes(مصطلح_صيغ,ربط="110")"#)
                .matches_cell(CELL)
                .unwrap()
        );
    }

    #[test]
    fn a_star_pattern_matches_an_item_of_a_list() {
        assert!(
            q(r#"Attributes(مصطلح_صيغ,ربط="* 110 *")"#)
                .matches_cell(CELL)
                .unwrap()
        );
        assert!(
            q(r#"Attributes(مصطلح_صيغ,ربط="* 54 *")"#)
                .matches_cell(CELL)
                .unwrap()
        );
        assert!(
            !q(r#"Attributes(مصطلح_صيغ,ربط="* 11 *")"#)
                .matches_cell(CELL)
                .unwrap()
        );
    }

    #[test]
    fn several_conditions_hold_on_the_same_element() {
        assert!(
            q(r#"Attributes(متن,نوع="قدسي"&ربط="7")"#)
                .matches_cell(CELL)
                .unwrap()
        );
        assert!(
            !q(r#"Attributes(متن,نوع="قدسي"&ربط="8")"#)
                .matches_cell(CELL)
                .unwrap()
        );
        assert!(
            q(r#"Attributes(متن,نوع="قدسي")"#)
                .matches_cell(CELL)
                .unwrap()
        );
    }

    #[test]
    fn a_cell_without_markup_never_matches() {
        assert!(
            !q(r#"Attributes(راوي,ربط="1")"#)
                .matches_cell("plain")
                .unwrap()
        );
    }

    #[test]
    fn badly_formed_conditions_are_refused() {
        assert!(AttrQuery::parse("Attributes(راوي,ربط=3919)").is_err());
        assert!(AttrQuery::parse("Attributes(راوي,ربط=\"1\") junk").is_err());
        assert!(AttrQuery::parse("Attributes(").is_err());
    }
}
