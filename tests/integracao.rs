use ara1395::grafico::chart_svg;
use ara1395::json::parse_items;
use ara1395::nucleo::{curate, demo_items, normalize_url, summary_json};
use ara1395::web::PAGE;
use std::collections::BTreeSet;

fn keys_of(lang: &str) -> BTreeSet<String> {
    // Extract the dictionary block `lang:{...}` from the served page and
    // collect its top-level keys.
    let pat = format!("\n{}:{{", lang);
    let start = PAGE.find(&pat).expect("dictionary present") + pat.len();
    let rel = ["},\n", "\n};"].iter().filter_map(|p| PAGE[start..].find(p)).min().unwrap_or(PAGE.len() - start);
    let end = start + rel;
    let block = &PAGE[start..end];
    let mut keys = BTreeSet::new();
    for part in block.split(',') {
        if let Some((k, _)) = part.split_once(':') {
            let k = k.trim().trim_matches(|c| c == '{' || c == '}' || c == '\n');
            if !k.is_empty() && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                keys.insert(k.to_string());
            }
        }
    }
    keys
}

#[test]
fn demo_and_json() {
    let s = curate(&demo_items(), 6).unwrap();
    assert_eq!(s.selected.len(), 6);
    let j = summary_json(&s);
    assert!(j.contains("\"selected\"") && j.contains("\"duplicates\""));
    assert!(j.contains("portal.example/home"));
}

#[test]
fn parse_example_shape() {
    let raw = std::fs::read_to_string("exemplo/acervo.json").unwrap();
    let (items, limit) = parse_items(&raw).unwrap();
    assert_eq!(items.len(), 10);
    assert_eq!(limit, 6);
    assert!(curate(&items, limit).is_ok());
}

#[test]
fn duplicates_by_normalized_url() {
    assert_eq!(
        normalize_url("http://www.a.example/x/?utm_source=n"),
        normalize_url("https://a.example/x")
    );
}

#[test]
fn chart_is_deterministic() {
    assert_eq!(chart_svg(&demo_items()), chart_svg(&demo_items()));
    assert!(chart_svg(&demo_items()).contains("ARA 1395"));
}

#[test]
fn trilingual_page() {
    for lang in ["en", "pt", "es"] {
        assert!(PAGE.contains(&format!("data-lang=\"{}\"", lang)), "selector {}", lang);
    }
    assert!(PAGE.contains("localStorage"));
    assert!(PAGE.contains("document.documentElement.lang"));
    let (en, pt, es) = (keys_of("en"), keys_of("pt"), keys_of("es"));
    assert!(en.len() >= 20, "en keys: {:?}", en);
    assert_eq!(en, pt, "en/pt key sets differ");
    assert_eq!(en, es, "en/es key sets differ");
}

#[test]
fn trilingual_readmes_link_each_other() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(f).unwrap_or_else(|_| panic!("{} exists", f));
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
            assert!(text.contains(link), "{} links {}", f, link);
        }
    }
}
