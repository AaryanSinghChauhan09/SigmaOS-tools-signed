//! Integration tests for sigmaos-tools-signed.

use sigmaos_tools_signed::{
    format_date, plan_update, serialize_update, PdfDocument, PlacedField, Rect,
};

#[test]
fn test_sign_workflow() {
    let mut doc = PdfDocument::new(2);
    for n in 1..=2 {
        doc.page_mut(n)
            .unwrap()
            .add_field(PlacedField::signature(
                Rect {
                    x: 50.0,
                    y: 700.0,
                    width: 200.0,
                    height: 30.0,
                },
                "Alice",
            ))
            .unwrap();
    }
    doc.validate().unwrap();
    let plan = plan_update(&doc).unwrap();
    assert!(plan.valid);
    assert!(plan.new_objects >= 2);
    let bytes = serialize_update(&plan.update);
    assert!(bytes.contains("%%EOF"));
}

#[test]
fn test_field_placement_validation() {
    let mut doc = PdfDocument::new(1);
    let bad = PlacedField::text(
        Rect {
            x: 500.0,
            y: 700.0,
            width: 200.0,
            height: 20.0,
        },
        "x",
    );
    assert!(doc.page_mut(1).unwrap().add_field(bad).is_err());
}

#[test]
fn test_date_formatting() {
    assert_eq!(format_date(0), "1970-01-01");
}
