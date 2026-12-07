//! signed — PDF signing/filling CLI.

use sigmaos_tools_signed::{plan_update, serialize_update, PdfDocument, PlacedField, Rect};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: signed <pages> <signer-name>   (demo: plan a signed doc)");
        std::process::exit(1);
    }
    let pages: usize = args[1].parse().unwrap_or(1);
    let name = args[2].clone();
    let mut doc = PdfDocument::new(pages);
    for n in 1..=pages {
        doc.page_mut(n)
            .unwrap()
            .add_field(PlacedField::signature(
                Rect {
                    x: 50.0,
                    y: 700.0,
                    width: 200.0,
                    height: 30.0,
                },
                name.clone(),
            ))
            .unwrap();
        doc.page_mut(n)
            .unwrap()
            .add_field(PlacedField::date(
                Rect {
                    x: 50.0,
                    y: 680.0,
                    width: 100.0,
                    height: 14.0,
                },
                0,
            ))
            .unwrap();
    }
    match plan_update(&doc) {
        Ok(plan) => {
            println!(
                "signed: {} pages, {} fields → {} new objects",
                pages,
                doc.field_count(),
                plan.new_objects
            );
            let _ = serialize_update(&plan.update);
        }
        Err(e) => {
            eprintln!("signed: {e}");
            std::process::exit(1);
        }
    }
}
