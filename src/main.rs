use ara1395::grafico::chart_svg;
use ara1395::json::parse_items;
use ara1395::nucleo::{curate, demo_items, summary_json, Summary};
use ara1395::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1395 — Curador de Memória da Internet (demo, 2026-12-17)",
        "es" => "ARA 1395 — Curador de Memoria de Internet (demo, 2026-12-17)",
        _ => "ARA 1395 — Internet Memory Curator (demo, 2026-12-17)",
    };
    println!("{}", title);
    println!("Exhibition wall (diversified by theme/era):");
    for x in &s.selected {
        println!(
            "- {} {:<28} score {:>5.2} [{:<13} {:<12}] {}",
            x.year, x.title, x.score, x.era, x.theme, x.card
        );
    }
    for (u, c) in &s.duplicates {
        println!("duplicate x{} {}", c, u);
    }
    println!(
        "{} items · {} unique · {} duplicate group(s) · mean score {:.2}",
        s.count,
        s.unique,
        s.duplicates.len(),
        s.mean_score
    );
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code,
        ctype,
        body.len(),
        body
    );
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:13950").expect("bind 127.0.0.1:13950");
    println!("ARA 1395 Internet Memory Curator at http://127.0.0.1:13950");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 {
                break;
            }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos]
                    .lines()
                    .find_map(|l| {
                        l.to_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse().ok())
                    })
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want {
                    break;
                }
            }
            if raw.len() > 1_000_000 {
                break;
            }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1395\",\"porta\":13950}");
        } else if first.starts_with("GET /api/demo") {
            let s = curate(&demo_items(), 6).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/curate") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_items(body).and_then(|(items, limit)| curate(&items, limit)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", ara1395::json::escape(&e))),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args
        .windows(2)
        .find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str())
        .unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1395 1.0.0"),
        "demo" => show(&curate(&demo_items(), 6).unwrap(), lang),
        "curate" => {
            let path = args.get(1).expect("usage: ara1395 curate exemplo/acervo.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let (items, limit) = parse_items(&raw).expect("parse items");
            show(&curate(&items, limit).expect("curate"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_items())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | curate <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
