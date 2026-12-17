use crate::nucleo::{curate, Item};

/// Curation score bars for the demo wall, deterministic byte-for-byte.
pub fn chart_svg(items: &[Item]) -> String {
    let s = curate(items, 6).expect("demo items are valid");
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 520\" role=\"img\" aria-label=\"Curation score by selected item\">\n");
    out.push_str("<rect width=\"880\" height=\"520\" fill=\"#020617\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"23\" font-weight=\"700\" fill=\"#dbeafe\">ARA 1395 — Exhibition wall scores (0-10)</text>\n");
    for (i, a) in s.selected.iter().enumerate() {
        let y = 84 + i * 66;
        let w = a.score / 10.0 * 430.0;
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" fill=\"#93c5fd\">{} {}</text>",
            y + 22, a.year, a.title
        ));
        out.push_str(&format!(
            "<rect x=\"330\" y=\"{}\" width=\"{:.1}\" height=\"34\" rx=\"8\" fill=\"#2563eb\" stroke=\"#38bdf8\"/>",
            y, w
        ));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" font-weight=\"700\" fill=\"#ffffff\">{:.2} {}</text>\n",
            342.0 + w, y + 22, a.score, a.era
        ));
    }
    out.push_str(&format!(
        "<text x=\"40\" y=\"500\" font-family=\"monospace\" font-size=\"14\" fill=\"#64748b\">{} items · {} unique · {} duplicate group(s) · mean {:.2}</text>\n</svg>\n",
        s.count, s.unique, s.duplicates.len(), s.mean_score
    ));
    out
}
