//! Curation core over LOCAL metadata supplied by the user.
//! This agent never fetches URLs: it only scores, deduplicates and
//! contextualises records the user already has (title, url, year, theme,
//! quality 0-10, description). Reference year is fixed for determinism.
use std::collections::BTreeMap;

pub const REF_YEAR: i32 = 2026;

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub title: String,
    pub url: String,
    pub year: i32,
    pub theme: String,
    pub quality: f64,
    pub description: String,
}

#[derive(Clone, Debug)]
pub struct Scored {
    pub title: String,
    pub url: String,
    pub normalized: String,
    pub year: i32,
    pub theme: String,
    pub era: &'static str,
    pub quality: f64,
    pub context: f64,
    pub age_bonus: f64,
    pub rarity: f64,
    pub score: f64,
    pub description: String,
    pub card: String,
}

#[derive(Clone, Debug)]
pub struct Summary {
    pub count: usize,
    pub unique: usize,
    pub duplicates: Vec<(String, usize)>,
    pub themes: Vec<(String, usize)>,
    pub eras: Vec<(String, usize)>,
    pub mean_score: f64,
    pub ranked: Vec<Scored>,
    pub selected: Vec<Scored>,
}

/// Era buckets for web history.
pub fn era_of(year: i32) -> &'static str {
    match year {
        ..=1994 => "pioneers",
        1995..=2000 => "early-web",
        2001..=2007 => "web2-rise",
        2008..=2015 => "social-mobile",
        _ => "platform-era",
    }
}

/// Normalise a URL for duplicate detection: lowercase, drop scheme,
/// leading www., fragment, tracking query params and trailing slash.
pub fn normalize_url(url: &str) -> String {
    let mut s = url.trim().to_lowercase();
    for p in ["https://", "http://"] {
        if let Some(r) = s.strip_prefix(p) {
            s = r.to_string();
        }
    }
    if let Some(r) = s.strip_prefix("www.") {
        s = r.to_string();
    }
    if let Some(i) = s.find('#') {
        s.truncate(i);
    }
    if let Some(i) = s.find('?') {
        let (base, query) = s.split_at(i);
        let kept: Vec<&str> = query[1..]
            .split('&')
            .filter(|kv| {
                let k = kv.split('=').next().unwrap_or("");
                !k.starts_with("utm_") && k != "ref" && k != "fbclid"
            })
            .collect();
        s = if kept.is_empty() {
            base.to_string()
        } else {
            format!("{}?{}", base, kept.join("&"))
        };
    }
    while s.ends_with('/') {
        s.pop();
    }
    s
}

/// Context score 0-10 from description length (words).
pub fn context_score(description: &str) -> f64 {
    let words = description.split_whitespace().count();
    match words {
        0 => 0.0,
        1..=4 => 2.5,
        5..=11 => 5.0,
        12..=24 => 7.5,
        _ => 10.0,
    }
}

/// Age bonus 0-10: older captures are scarcer; saturates at 30 years.
pub fn age_bonus(year: i32) -> f64 {
    let age = (REF_YEAR - year).clamp(0, 30) as f64;
    age / 30.0 * 10.0
}

fn context_card(it: &Item, era: &str, rarity: f64, context: f64) -> String {
    let mut notes: Vec<&str> = Vec::new();
    if it.year <= 2000 {
        notes.push("early capture, scarce survival");
    }
    if rarity >= 7.5 {
        notes.push("rare theme in this collection");
    }
    if context >= 7.5 {
        notes.push("well contextualised");
    } else if context == 0.0 {
        notes.push("needs a context note before exhibiting");
    }
    if it.quality >= 8.0 {
        notes.push("high capture quality");
    }
    if notes.is_empty() {
        notes.push("solid representative piece");
    }
    format!("{} · {} · {}", era, it.theme, notes.join("; "))
}

pub fn curate(items: &[Item], limit: usize) -> Result<Summary, String> {
    if items.is_empty() {
        return Err("no items".into());
    }
    for it in items {
        if it.title.trim().is_empty() || it.url.trim().is_empty() {
            return Err("item missing title or url".into());
        }
        if !(0.0..=10.0).contains(&it.quality) {
            return Err(format!("quality out of 0-10 for {}", it.title));
        }
        if !(1989..=REF_YEAR).contains(&it.year) {
            return Err(format!("year out of range for {}", it.title));
        }
    }
    let mut theme_count: BTreeMap<String, usize> = BTreeMap::new();
    let mut url_count: BTreeMap<String, usize> = BTreeMap::new();
    for it in items {
        *theme_count.entry(it.theme.clone()).or_default() += 1;
        *url_count.entry(normalize_url(&it.url)).or_default() += 1;
    }
    let n = items.len() as f64;
    let mut ranked: Vec<Scored> = items
        .iter()
        .map(|it| {
            let context = context_score(&it.description);
            let age = age_bonus(it.year);
            // Rarity 0-10: a theme held by few items scores higher.
            let share = *theme_count.get(&it.theme).unwrap_or(&1) as f64 / n;
            let rarity = (1.0 - share) * 10.0;
            let score = 0.45 * it.quality + 0.25 * context + 0.15 * age + 0.15 * rarity;
            let era = era_of(it.year);
            Scored {
                title: it.title.clone(),
                url: it.url.clone(),
                normalized: normalize_url(&it.url),
                year: it.year,
                theme: it.theme.clone(),
                era,
                quality: it.quality,
                context,
                age_bonus: age,
                rarity,
                score,
                description: it.description.clone(),
                card: context_card(it, era, rarity, context),
            }
        })
        .collect();
    ranked.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap()
            .then(a.title.cmp(&b.title))
    });

    // Greedy diversified selection: each pick is penalised for themes and
    // eras already on the wall, and duplicate URLs are never picked twice.
    let mut selected: Vec<Scored> = Vec::new();
    let mut pool: Vec<Scored> = ranked.clone();
    while selected.len() < limit && !pool.is_empty() {
        let mut best: Option<usize> = None;
        let mut best_adj = f64::MIN;
        for (i, cand) in pool.iter().enumerate() {
            if selected.iter().any(|s| s.normalized == cand.normalized) {
                continue;
            }
            let theme_hits = selected.iter().filter(|s| s.theme == cand.theme).count() as f64;
            let era_hits = selected.iter().filter(|s| s.era == cand.era).count() as f64;
            let adj = cand.score - 0.9 * theme_hits - 0.6 * era_hits;
            if adj > best_adj {
                best_adj = adj;
                best = Some(i);
            }
        }
        match best {
            Some(i) => selected.push(pool.remove(i)),
            None => break,
        }
    }

    let duplicates: Vec<(String, usize)> =
        url_count.iter().filter(|(_, c)| **c > 1).map(|(u, c)| (u.clone(), *c)).collect();
    let mut era_count: BTreeMap<String, usize> = BTreeMap::new();
    for it in items {
        *era_count.entry(era_of(it.year).to_string()).or_default() += 1;
    }
    Ok(Summary {
        count: items.len(),
        unique: url_count.len(),
        duplicates,
        themes: theme_count.into_iter().collect(),
        eras: era_count.into_iter().collect(),
        mean_score: ranked.iter().map(|s| s.score).sum::<f64>() / n,
        ranked,
        selected,
    })
}

pub fn demo_items() -> Vec<Item> {
    let mk = |t: &str, u: &str, y: i32, th: &str, q: f64, d: &str| Item {
        title: t.into(),
        url: u.into(),
        year: y,
        theme: th.into(),
        quality: q,
        description: d.into(),
    };
    vec![
        mk("First homepage sketch", "https://www.museum.example/first-page/", 1993, "origins", 7.0,
           "Hand written page with links list and a guestbook, captured before frames existed anywhere on the public web."),
        mk("Dial-up portal front page", "http://portal.example/home?utm_source=old", 1998, "portals", 8.0,
           "Portal home with weather, chat rooms and classifieds, the daily starting point for a whole generation of new users."),
        mk("Dial-up portal (mirror)", "https://portal.example/home", 1998, "portals", 6.0, ""),
        mk("Fan forum thread archive", "https://forum.example/threads/final", 2003, "communities", 9.0,
           "Long running fan forum thread with signatures, avatars and moderation notes preserved across three platform migrations."),
        mk("Photo blog daily series", "https://photoblog.example/day-100", 2006, "blogs", 8.5,
           "One photo a day for a year, early camera phone images with short captions and a loyal comment circle."),
        mk("Flash game splash page", "https://games.example/arcade", 2005, "games", 7.5,
           "Arcade splash page with high score table and plugin warning, typical of browser games before mobile stores."),
        mk("Community wiki main page", "https://wiki.example/Main_Page", 2009, "communities", 9.5,
           "Community wiki front page showing featured article, recent changes and the editing culture that built it together."),
        mk("Local newspaper homepage", "https://gazette.example/", 2012, "news", 6.5,
           "Regional newspaper homepage with paywall banner and breaking news ticker from the print to digital transition years."),
        mk("Indie web revival manifesto", "https://indieweb.example/manifesto", 2021, "origins", 8.0,
           "Manifesto for personal websites and owning your content, linking back to the earliest homepage culture of the web."),
        mk("Retro computing webring", "https://webring.example/ring", 1999, "communities", 5.5, "Webring hub page."),
    ]
}

pub fn summary_json(s: &Summary) -> String {
    let esc = crate::json::escape;
    let item = |x: &Scored| {
        format!(
            "{{\"title\":\"{}\",\"url\":\"{}\",\"normalized\":\"{}\",\"year\":{},\"theme\":\"{}\",\"era\":\"{}\",\"quality\":{:.2},\"context\":{:.2},\"age_bonus\":{:.2},\"rarity\":{:.2},\"score\":{:.2},\"description\":\"{}\",\"card\":\"{}\"}}",
            esc(&x.title), esc(&x.url), esc(&x.normalized), x.year, esc(&x.theme), x.era,
            x.quality, x.context, x.age_bonus, x.rarity, x.score, esc(&x.description), esc(&x.card)
        )
    };
    let pairs = |v: &[(String, usize)]| {
        v.iter()
            .map(|(k, c)| format!("{{\"name\":\"{}\",\"count\":{}}}", esc(k), c))
            .collect::<Vec<_>>()
            .join(",")
    };
    format!(
        "{{\"count\":{},\"unique\":{},\"mean_score\":{:.2},\"duplicates\":[{}],\"themes\":[{}],\"eras\":[{}],\"ranked\":[{}],\"selected\":[{}]}}",
        s.count,
        s.unique,
        s.mean_score,
        s.duplicates
            .iter()
            .map(|(u, c)| format!("{{\"url\":\"{}\",\"count\":{}}}", esc(u), c))
            .collect::<Vec<_>>()
            .join(","),
        pairs(&s.themes),
        pairs(&s.eras),
        s.ranked.iter().map(item).collect::<Vec<_>>().join(","),
        s.selected.iter().map(item).collect::<Vec<_>>().join(",")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn eras() {
        assert_eq!(era_of(1993), "pioneers");
        assert_eq!(era_of(1998), "early-web");
        assert_eq!(era_of(2005), "web2-rise");
        assert_eq!(era_of(2012), "social-mobile");
        assert_eq!(era_of(2021), "platform-era");
    }
    #[test]
    fn normalize() {
        assert_eq!(normalize_url("HTTPS://www.Portal.example/home/?utm_source=x#top"), "portal.example/home");
        assert_eq!(normalize_url("http://a.example/p?id=3&utm_medium=m"), "a.example/p?id=3");
    }
    #[test]
    fn context_and_age() {
        assert_eq!(context_score(""), 0.0);
        assert_eq!(context_score("one two three"), 2.5);
        assert!(age_bonus(1996) > age_bonus(2020));
        assert_eq!(age_bonus(2026), 0.0);
    }
    #[test]
    fn demo_curation() {
        let s = curate(&demo_items(), 6).unwrap();
        assert_eq!(s.count, 10);
        assert_eq!(s.unique, 9);
        assert_eq!(s.duplicates.len(), 1);
        assert_eq!(s.selected.len(), 6);
        // no duplicate URL on the wall
        let mut seen = std::collections::HashSet::new();
        assert!(s.selected.iter().all(|x| seen.insert(x.normalized.clone())));
        // diversified: at least 4 themes and 3 eras among 6 picks
        let themes: std::collections::HashSet<_> = s.selected.iter().map(|x| &x.theme).collect();
        let eras: std::collections::HashSet<_> = s.selected.iter().map(|x| x.era).collect();
        assert!(themes.len() >= 4, "{:?}", themes);
        assert!(eras.len() >= 3, "{:?}", eras);
        assert!(s.ranked[0].score >= s.ranked[9].score);
    }
    #[test]
    fn validation() {
        assert!(curate(&[], 6).is_err());
        let mut bad = demo_items();
        bad[0].quality = 11.0;
        assert!(curate(&bad, 6).is_err());
        let mut bad2 = demo_items();
        bad2[0].year = 1800;
        assert!(curate(&bad2, 6).is_err());
    }
}
