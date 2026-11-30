//! A network from the structure analyses as GraphML (Gephi, Cytoscape) or Pajek .net
//! (VOSviewer, Pajek, Gephi), so it can be laid out and styled in those tools.

use crate::analysis::network::Network;
use crate::error::{AppError, AppResult};
use std::fmt::Write;

/// Text safe inside XML attributes and elements; characters XML forbids are dropped.
fn xml(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c if (c as u32) < 0x20 && !matches!(c, '\t' | '\n' | '\r') => {}
            c => out.push(c),
        }
    }
    out
}

fn graphml(net: &Network) -> String {
    let mut out = String::from(concat!(
        r#"<?xml version="1.0" encoding="UTF-8"?>"#, "\n",
        r#"<graphml xmlns="http://graphml.graphdrawing.org/xmlns">"#, "\n",
        r#"  <key id="label" for="node" attr.name="label" attr.type="string"/>"#, "\n",
        r#"  <key id="count" for="node" attr.name="count" attr.type="int"/>"#, "\n",
        r#"  <key id="cluster" for="node" attr.name="cluster" attr.type="int"/>"#, "\n",
        r#"  <key id="weight" for="edge" attr.name="weight" attr.type="double"/>"#, "\n",
        r#"  <key id="links" for="edge" attr.name="links" attr.type="int"/>"#, "\n",
        r#"  <graph id="celah" edgedefault="undirected">"#, "\n",
    ));
    for (i, n) in net.nodes.iter().enumerate() {
        let _ = writeln!(
            out,
            r#"    <node id="n{i}"><data key="label">{}</data><data key="count">{}</data><data key="cluster">{}</data></node>"#,
            xml(&n.label), n.count, n.cluster + 1
        );
    }
    for (i, e) in net.edges.iter().enumerate() {
        let _ = writeln!(
            out,
            r#"    <edge id="e{i}" source="n{}" target="n{}"><data key="weight">{:.4}</data><data key="links">{}</data></edge>"#,
            e.from, e.to, e.weight, e.count
        );
    }
    out.push_str("  </graph>\n</graphml>\n");
    out
}

/// Pajek: vertices are numbered from 1; labels are quoted, so quotes inside become apostrophes.
fn pajek(net: &Network) -> String {
    let mut out = format!("*Vertices {}\n", net.nodes.len());
    for (i, n) in net.nodes.iter().enumerate() {
        let label: String = n.label.chars().map(|c| if c == '"' { '\'' } else if c.is_control() { ' ' } else { c }).collect();
        let _ = writeln!(out, "{} \"{label}\"", i + 1);
    }
    out.push_str("*Edges\n");
    for e in &net.edges {
        // VOSviewer reads the link strength as the number of shared documents.
        let _ = writeln!(out, "{} {} {}", e.from + 1, e.to + 1, e.count);
    }
    out
}

/// The file content and its extension: "graphml" or "pajek" (.net).
pub fn write(net: &Network, format: &str) -> AppResult<(String, &'static str)> {
    match format {
        "graphml" => Ok((graphml(net), "graphml")),
        "pajek" => Ok((pajek(net), "net")),
        _ => Err(AppError::Invalid(crate::tr!("format jaringan tidak dikenal", "unknown network format").into())),
    }
}

#[cfg(test)]
mod tests {
    use super::write;
    use crate::analysis::network::{Edge, Network, Node};

    fn net() -> Network {
        let node = |label: &str, cluster| Node { key: label.to_lowercase(), label: label.into(), count: 3, cluster };
        Network {
            nodes: vec![node("Chen \"L\" & co", 0), node("Rahman <M>", 1)],
            edges: vec![Edge { from: 0, to: 1, count: 2, weight: 0.5 }],
            clusters: Vec::new(),
            bridges: Vec::new(),
        }
    }

    #[test]
    fn writes_escaped_graphml_and_one_based_pajek() {
        let (g, ext) = write(&net(), "graphml").unwrap();
        assert_eq!(ext, "graphml");
        assert!(g.contains("Chen &quot;L&quot; &amp; co") && g.contains("Rahman &lt;M&gt;"));
        assert!(g.contains(r#"source="n0" target="n1""#));
        let (p, ext) = write(&net(), "pajek").unwrap();
        assert_eq!(ext, "net");
        assert_eq!(p, "*Vertices 2\n1 \"Chen 'L' & co\"\n2 \"Rahman <M>\"\n*Edges\n1 2 2\n");
        assert!(write(&net(), "csv").is_err());
    }
}
