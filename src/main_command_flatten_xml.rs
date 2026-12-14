use std::collections::HashMap;

use quick_xml::escape::resolve_predefined_entity;
use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;

use crate::main_command_flatten_impl::{EntryKind, FlatEntry};

struct XmlNode {
    name: String,
    attributes: Vec<(String, String)>,
    text: String,
    children: Vec<XmlNode>,
}

// Both walking the tree and dropping it use the call stack. The output
// --max-depth option does not limit the parser's allocation or nesting.
const MAX_XML_DEPTH: usize = 256;

impl XmlNode {
    fn from_element(element: &BytesStart<'_>, depth: usize) -> anyhow::Result<Self> {
        anyhow::ensure!(
            depth <= MAX_XML_DEPTH,
            "XML nesting exceeds {MAX_XML_DEPTH} levels"
        );
        let mut attributes = Vec::new();
        for attr in element.attributes() {
            let attr = attr?;
            attributes.push((
                std::str::from_utf8(attr.key.as_ref())?.to_owned(),
                std::str::from_utf8(&attr.value)?.to_owned(),
            ));
        }
        Ok(Self {
            name: std::str::from_utf8(element.name().as_ref())?.to_owned(),
            attributes,
            text: String::new(),
            children: Vec::new(),
        })
    }

    fn append_text(&mut self, text: &str) {
        let text = text.trim();
        if !text.is_empty() {
            if !self.text.is_empty() {
                self.text.push(' ');
            }
            self.text.push_str(text);
        }
    }
}

fn parse_xml_tree(xml: &str) -> anyhow::Result<Vec<XmlNode>> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().expand_empty_elements = true;
    let mut root_nodes = Vec::new();
    let mut stack: Vec<XmlNode> = Vec::new();
    let mut text = String::new();

    loop {
        let event = reader
            .read_event()
            .map_err(|e| anyhow::anyhow!("XML parse error: {e}"))?;
        // quick-xml emits character/entity references as separate events.
        // Trim only at markup boundaries, preserving spaces around each reference.
        if !matches!(event, Event::Text(_) | Event::GeneralRef(_)) && !text.is_empty() {
            if let Some(node) = stack.last_mut() {
                node.append_text(&text);
            }
            text.clear();
        }
        match event {
            Event::Start(e) => stack.push(XmlNode::from_element(&e, stack.len() + 1)?),
            Event::End(_) => {
                let node = stack
                    .pop()
                    .ok_or_else(|| anyhow::anyhow!("Unexpected XML end tag"))?;
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(node);
                } else {
                    root_nodes.push(node);
                }
            }
            Event::Text(e) => text.push_str(&e.decode()?),
            Event::GeneralRef(e) => {
                if let Some(ch) = e.resolve_char_ref()? {
                    text.push(ch);
                } else {
                    let name = e.decode()?;
                    let value = resolve_predefined_entity(&name)
                        .ok_or_else(|| anyhow::anyhow!("Unsupported XML entity reference"))?;
                    text.push_str(value);
                }
            }
            Event::CData(e) => {
                if let Some(node) = stack.last_mut() {
                    node.append_text(&e.decode()?);
                }
            }
            Event::Eof => {
                anyhow::ensure!(stack.is_empty(), "Unclosed XML element");
                return Ok(root_nodes);
            }
            _ => {}
        }
    }
}

fn flatten_xml_tree(
    nodes: &[XmlNode],
    prefix: &str,
    separator: char,
    max_depth: usize,
    current_depth: usize,
    entries: &mut Vec<FlatEntry>,
) {
    let mut name_counts: HashMap<&str, usize> = HashMap::new();
    for node in nodes {
        *name_counts.entry(&node.name).or_insert(0) += 1;
    }

    let mut name_indices: HashMap<&str, usize> = HashMap::new();

    for node in nodes {
        let count = name_counts[node.name.as_str()];
        let idx = name_indices.entry(&node.name).or_insert(0);

        let segment = if count > 1 {
            format!("{}[{}]", node.name, idx)
        } else {
            node.name.clone()
        };
        *idx += 1;

        let path = if prefix.is_empty() {
            segment
        } else {
            format!("{}{}{}", prefix, separator, segment)
        };

        for (attr_name, attr_value) in &node.attributes {
            entries.push(FlatEntry {
                path: format!("{}@{}", path, attr_name),
                value: Some(attr_value.clone()),
                kind: EntryKind::Attribute,
            });
        }

        if !node.text.is_empty() {
            entries.push(FlatEntry {
                path: path.clone(),
                value: Some(node.text.clone()),
                kind: EntryKind::Text,
            });
        }

        if max_depth == 0 || current_depth < max_depth {
            if !node.children.is_empty() {
                flatten_xml_tree(
                    &node.children,
                    &path,
                    separator,
                    max_depth,
                    current_depth + 1,
                    entries,
                );
            }
        }
    }
}

pub fn flatten_xml(
    content: &str,
    separator: char,
    max_depth: usize,
) -> anyhow::Result<Vec<FlatEntry>> {
    let nodes = parse_xml_tree(content)?;
    let mut entries = Vec::new();
    flatten_xml_tree(&nodes, "", separator, max_depth, 0, &mut entries);
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn references_preserve_text_boundaries_and_cdata_is_literal() {
        let xml = "<p>A&amp;B &lt; &#67;&#x44;<![CDATA[&amp;]]></p>";
        let entries = flatten_xml(xml, '.', 0).unwrap();
        assert_eq!(entries[0].value.as_deref(), Some("A&B < CD &amp;"));
    }

    #[test]
    fn malformed_attributes_entities_and_incomplete_documents_fail() {
        for xml in [r#"<p a="1" a="2"/>"#, "<p>&unknown;</p>", "<p>unfinished"] {
            assert!(flatten_xml(xml, '.', 0).is_err(), "{xml}");
        }
    }

    #[test]
    fn parsing_depth_is_bounded_even_for_shallow_output() {
        let nested = |n| format!("{}<leaf/>{}", "<p>".repeat(n), "</p>".repeat(n));
        assert!(flatten_xml(&nested(MAX_XML_DEPTH - 1), '.', 1).is_ok());
        assert!(flatten_xml(&nested(MAX_XML_DEPTH), '.', 1).is_err());
    }
}
