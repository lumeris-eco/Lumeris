//! XML reading and the two walk disciplines of the XML loaders: [`walk_factory`] (an error skips only the
//! failing node's subtree) and [`walk_abort`] (the first error aborts the rest of the file).

use encoding_rs::{Encoding, UTF_8, UTF_16BE, UTF_16LE};
use roxmltree::{Document, Node, ParsingOptions};

/// Node cap per document; the largest shipped XML is far below it.
pub const MAX_NODES: u32 = 4_000_000;
/// Element nesting the walkers follow (recursion guard); shipped files nest fewer than 10 levels.
pub const MAX_DEPTH: usize = 64;

fn too_deep() -> String {
    format!("elements nested deeper than {MAX_DEPTH}")
}

#[derive(Debug, thiserror::Error)]
pub enum XmlLoadError {
    #[error("unknown XML encoding {0:?}")]
    UnknownEncoding(String),
    #[error("invalid bytes for encoding {0}")]
    BadBytes(&'static str),
    #[error(transparent)]
    Parse(#[from] roxmltree::Error),
    #[error("no root element")]
    NoRoot,
}

/// `encoding="…"` from an XML declaration at the start of `bytes`.
fn declared_encoding(bytes: &[u8]) -> Option<&str> {
    let head = std::str::from_utf8(&bytes[..bytes.len().min(256)]).ok().or_else(|| {
        // a multi-byte char may straddle byte 256; the declaration itself is ASCII
        let end = bytes.iter().take(256).position(|&b| b == b'>')? + 1;
        std::str::from_utf8(&bytes[..end]).ok()
    })?;
    let decl = head.strip_prefix("<?xml")?;
    let decl = &decl[..decl.find("?>")?];
    let i = decl.find("encoding")? + "encoding".len();
    let rest = decl[i..].trim_start().strip_prefix('=')?.trim_start();
    let q = rest.chars().next().filter(|c| *c == '"' || *c == '\'')?;
    let rest = &rest[1..];
    Some(&rest[..rest.find(q)?])
}

/// Decodes an XML file: BOM, else declared encoding, else UTF-8. UTF-8/UTF-16 are strict: invalid bytes are an
/// error and the file is skipped. A declared multi-byte code page (`MobAI.xml`: `gb2312` = GBK) decodes lossily,
/// invalid bytes becoming U+FFFD.
pub fn parse_xml_bytes(bytes: &[u8]) -> Result<String, XmlLoadError> {
    let (enc, body) = match Encoding::for_bom(bytes) {
        Some((e, n)) => (e, &bytes[n..]),
        None => match declared_encoding(bytes) {
            Some(label) => {
                let e = Encoding::for_label(label.as_bytes())
                    .ok_or_else(|| XmlLoadError::UnknownEncoding(label.to_owned()))?;
                (e, bytes)
            }
            None => (UTF_8, bytes),
        },
    };
    if enc == UTF_8 || enc == UTF_16LE || enc == UTF_16BE {
        let text =
            enc.decode_without_bom_handling_and_without_replacement(body).ok_or(XmlLoadError::BadBytes(enc.name()))?;
        Ok(text.into_owned())
    } else {
        Ok(enc.decode_without_bom_handling(body).0.into_owned())
    }
}

/// roxmltree with document type declarations refused and the [`MAX_NODES`] cap. Encoding declarations are
/// ignored (text is already decoded).
pub fn parse_document(text: &str) -> Result<Document<'_>, XmlLoadError> {
    let opt = ParsingOptions { allow_dtd: false, nodes_limit: MAX_NODES, ..ParsingOptions::default() };
    Ok(Document::parse_with_options(text, opt)?)
}

/// The document element.
pub fn root_element<'a, 'i>(doc: &'a Document<'i>) -> Node<'a, 'i> {
    doc.root_element()
}

/// Element children in document order; comments, text and processing instructions are skipped.
pub fn elements<'a, 'i>(n: Node<'a, 'i>) -> impl Iterator<Item = Node<'a, 'i>> {
    n.children().filter(Node::is_element)
}

/// The element name in lower case.
pub fn name_lc(n: Node) -> String {
    n.tag_name().name().to_lowercase()
}

/// All descendant text, comments excluded; whitespace-only text nodes are dropped.
pub fn inner_text(n: Node) -> String {
    // XML white space only: a text node of U+3000 is real text.
    let xml_ws = |t: &str| t.bytes().all(|b| matches!(b, b' ' | b'\t' | b'\r' | b'\n'));
    n.descendants().filter(|d| d.is_text()).filter_map(|d| d.text()).filter(|t| !xml_ws(t)).collect()
}

/// The attribute `name`, `None` when absent.
pub fn attr<'a>(n: Node<'a, '_>, name: &str) -> Option<&'a str> {
    n.attribute(name)
}

/// The attribute `name`, `""` when absent.
pub fn get_attr<'a>(n: Node<'a, '_>, name: &str) -> &'a str {
    n.attribute(name).unwrap_or("")
}

/// The value of the first attribute in document order.
pub fn first_attr<'a>(n: Node<'a, '_>) -> Option<&'a str> {
    n.attributes().next().map(|a| a.value())
}

/// One record of an XML table. The walkers call `visit` for every element, pre-order, with its parent.
pub trait XmlRecord: Default {
    fn visit(&mut self, parent: Node, cur: Node) -> Result<(), String>;
}

/// Visits the subtree of `ele`; an error at a node skips that node's subtree only.
fn walk_contained<R: XmlRecord>(ele: Node, item: &mut R, errs: &mut Vec<String>, depth: usize) {
    for i in elements(ele) {
        if depth > MAX_DEPTH {
            errs.push(too_deep());
            return;
        }
        match item.visit(ele, i) {
            Ok(()) => walk_contained(i, item, errs, depth + 1),
            Err(e) => errs.push(e),
        }
    }
}

/// One record per element child of the root, each returned with its errors. A record whose top-level `visit`
/// failed is still returned half-filled; intentional: callers insert it anyway and warn.
/// Insert the results with [`Dup::LastWins`](super::table::Dup::LastWins).
pub fn walk_factory<R: XmlRecord>(root: Node) -> Vec<(R, Vec<String>)> {
    elements(root)
        .map(|j| {
            let mut item = R::default();
            let mut errs = Vec::new();
            match item.visit(root, j) {
                Ok(()) => walk_contained(j, &mut item, &mut errs, 1),
                Err(e) => errs.push(e),
            }
            (item, errs)
        })
        .collect()
}

fn walk_strict<R: XmlRecord>(ele: Node, item: &mut R, depth: usize) -> Result<(), String> {
    for i in elements(ele) {
        if depth > MAX_DEPTH {
            return Err(too_deep());
        }
        item.visit(ele, i)?;
        walk_strict(i, item, depth + 1)?;
    }
    Ok(())
}

/// The first error aborts the rest of the file; records completed before it
/// stay, the one being parsed is lost.
pub fn walk_abort<R: XmlRecord>(root: Node) -> (Vec<R>, Option<String>) {
    let mut out = Vec::new();
    for j in elements(root) {
        let mut item = R::default();
        if let Err(e) = item.visit(root, j).and_then(|()| walk_strict(j, &mut item, 1)) {
            return (out, Some(e));
        }
        out.push(item);
    }
    (out, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Rec {
        x: u32,
        z: u32,
    }

    impl XmlRecord for Rec {
        fn visit(&mut self, _parent: Node, cur: Node) -> Result<(), String> {
            let v = || inner_text(cur).parse::<u32>().map_err(|e| e.to_string());
            match name_lc(cur).as_str() {
                "x" => self.x = v()?,
                "y" => {
                    v()?;
                }
                "z" => self.z = v()?,
                _ => {}
            }
            Ok(())
        }
    }

    #[test]
    fn fx_vs_sx() {
        let text = "<R><A><x>1</x></A><A><x>bad</x></A><A><x>3</x></A></R>";
        let doc = parse_document(text).unwrap();
        let fx = walk_factory::<Rec>(doc.root_element());
        assert_eq!(fx.iter().map(|(r, e)| (r.x, e.len())).collect::<Vec<_>>(), [(1, 0), (0, 1), (3, 0)]);
        let (sx, err) = walk_abort::<Rec>(doc.root_element());
        assert_eq!(sx.iter().map(|r| r.x).collect::<Vec<_>>(), [1]);
        assert!(err.is_some());

        let doc = parse_document("<R><A><x>1</x><y>bad</y><z>2</z></A></R>").unwrap();
        let v = walk_factory::<Rec>(doc.root_element());
        assert_eq!((v[0].0.x, v[0].0.z, v[0].1.len()), (1, 2, 1));
    }

    #[test]
    fn decoding_and_helpers() {
        let gbk =
            b"<?xml version=\"1.0\" encoding=\"gb2312\"?><a n=\"\xc4\xe3\" m=\"2\"> <b>x</b>\n<!--c--><b>y</b></a>";
        let text = parse_xml_bytes(gbk).unwrap();
        let doc = parse_document(&text).unwrap();
        let a = root_element(&doc);
        assert_eq!(first_attr(a), Some("你"));
        assert_eq!(get_attr(a, "q"), "");
        assert_eq!(attr(a, "m"), Some("2"));
        assert_eq!(inner_text(a), "xy");
        let doc = parse_document("<a><b>\u{3000}</b> \n<b>x</b></a>").unwrap();
        assert_eq!(inner_text(root_element(&doc)), "\u{3000}x");
        assert_eq!(elements(a).count(), 2);
        assert!(parse_xml_bytes(b"<?xml version=\"1.0\" encoding=\"utf-8\"?><a>\xcc</a>").is_err());
        assert!(parse_xml_bytes(b"\xEF\xBB\xBF<a/>").is_ok());
        assert!(parse_document("<!DOCTYPE a [<!ENTITY e \"x\">]><a>&e;</a>").is_err());
    }
}
