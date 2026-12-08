//! signed — PDF signing/filling CLI.
//!
//! Usage:
//!   signed <pages> --signer <name> [--field <page>:<kind>:<x>,<y>,<w>,<h>[:<text>] ...]
//!   signed inspect <spec>     build a doc from a field spec file and print plan
//!
//! kind: sig | date | text. Without --field, a default signature+date pair is
//! placed at the bottom-left of every page (demo layout).

use sigmaos_tools_signed::{plan_update, serialize_update, PdfDocument, PlacedField, Rect};
use std::time::{SystemTime, UNIX_EPOCH};

fn parse_rect(s: &str) -> Result<Rect, String> {
    let v: Vec<&str> = s.split(',').collect();
    if v.len() != 4 {
        return Err(format!("rect needs x,y,w,h: {s}"));
    }
    Ok(Rect {
        x: v[0].parse().map_err(|_| "bad x")?,
        y: v[1].parse().map_err(|_| "bad y")?,
        width: v[2].parse().map_err(|_| "bad w")?,
        height: v[3].parse().map_err(|_| "bad h")?,
    })
}

fn now_ts() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// spec line: <page>:<kind>:<x>,<y>,<w>,<h>[:<text>]
fn parse_field(spec: &str, signer: &str) -> Result<(usize, PlacedField), String> {
    let mut it = spec.splitn(4, ':');
    let page: usize = it
        .next()
        .and_then(|s| s.parse().ok())
        .ok_or("field needs page")?;
    let kind = it.next().ok_or("field needs kind")?;
    // splitn(4) keeps any ':' inside the text payload intact.
    let rect_s = it.next().ok_or("field needs rect")?;
    let text = it.next();
    let rect = parse_rect(rect_s)?;
    let f = match kind {
        "sig" => PlacedField::signature(rect, signer),
        "date" => PlacedField::date(rect, now_ts()),
        "text" => PlacedField::text(rect, text.unwrap_or("").to_string()),
        other => return Err(format!("unknown field kind: {other}")),
    };
    Ok((page, f))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 2 {
        eprintln!("usage: signed <pages> --signer <name> [--field page:kind:x,y,w,h[:text]] ...");
        std::process::exit(2);
    }
    let pages: usize = match args[0].parse() {
        Ok(p) if p > 0 => p,
        _ => {
            eprintln!("signed: bad page count: {}", args[0]);
            std::process::exit(2);
        }
    };
    let signer = args
        .iter()
        .position(|a| a == "--signer")
        .and_then(|i| args.get(i + 1))
        .cloned()
        .unwrap_or_else(|| "SigmaOS User".to_string());

    let mut doc = PdfDocument::new(pages);
    let field_specs: Vec<&String> = args
        .iter()
        .enumerate()
        .filter(|(_, a)| a.as_str() == "--field")
        .filter_map(|(i, _)| args.get(i + 1))
        .collect();

    if field_specs.is_empty() {
        // Default layout: signature + date bottom-left of every page.
        for n in 1..=pages {
            let page = doc.page_mut(n).unwrap();
            page.add_field(PlacedField::signature(
                Rect {
                    x: 50.0,
                    y: 700.0,
                    width: 200.0,
                    height: 30.0,
                },
                signer.clone(),
            ))
            .unwrap();
            page.add_field(PlacedField::date(
                Rect {
                    x: 50.0,
                    y: 680.0,
                    width: 100.0,
                    height: 14.0,
                },
                now_ts(),
            ))
            .unwrap();
        }
    } else {
        for spec in field_specs {
            match parse_field(spec, &signer) {
                Ok((page_no, field)) => {
                    let Some(page) = doc.page_mut(page_no) else {
                        eprintln!("signed: page {page_no} out of range (1..={pages})");
                        std::process::exit(2);
                    };
                    if let Err(e) = page.add_field(field) {
                        eprintln!("signed: {e}");
                        std::process::exit(1);
                    }
                }
                Err(e) => {
                    eprintln!("signed: bad --field {spec:?}: {e}");
                    std::process::exit(2);
                }
            }
        }
    }

    if let Err(e) = doc.validate() {
        eprintln!("signed: {e}");
        std::process::exit(1);
    }
    match plan_update(&doc) {
        Ok(plan) => {
            println!(
                "signed: {} pages, {} fields → {} new objects",
                pages,
                doc.field_count(),
                plan.new_objects
            );
            let update = serialize_update(&plan.update);
            println!("--- incremental update ({} bytes) ---", update.len());
            print!("{update}");
        }
        Err(e) => {
            eprintln!("signed: {e}");
            std::process::exit(1);
        }
    }
}
