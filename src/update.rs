//! Incremental update plan — how a signed PDF is written.
//!
//! PDF signatures use incremental updates: new objects are appended and
//! a new xref/trailer points at them, preserving the original bytes.
//! This module models that plan: which objects to append (appearance
//! streams, updated page dicts, signature dict) and the xref offsets.

use crate::pdf::PdfDocument;

/// Objects appended by the update.
#[derive(Debug, Clone)]
pub struct IncrementalUpdate {
    /// Object bodies appended (obj num → content).
    pub objects: Vec<(u32, String)>,
    /// Byte offset where the update section starts (= original file len).
    pub start_offset: u64,
    /// New xref entries (obj num → offset in file).
    pub xref: Vec<(u32, u64)>,
}

/// Full update plan for signing a document.
#[derive(Debug, Clone)]
pub struct UpdatePlan {
    /// The incremental update to append.
    pub update: IncrementalUpdate,
    /// Number of new objects added.
    pub new_objects: usize,
    /// Whether document passes validation.
    pub valid: bool,
}

/// Build an update plan for `doc` — allocates object numbers after the
/// existing ones and lays out appearance streams for each field.
pub fn plan_update(doc: &PdfDocument) -> Result<UpdatePlan, crate::SignedError> {
    doc.validate()?;
    let _field_count = doc.field_count();
    // Object numbering: assume original has N objects; new objects start
    // after. We don't know N exactly — caller supplies via doc.original_len
    // only for offsets; object numbering uses a base of 1000 for the
    // appended revision (typical: original obj count + 1).
    let mut objects = Vec::new();
    let mut xref = Vec::new();
    let mut offset = doc.original_len;
    let mut obj_num = 1000u32;

    // For each page with fields, emit an updated page-content reference
    // plus one appearance stream object per field.
    for page in &doc.pages {
        if page.fields.is_empty() {
            continue;
        }
        for field in &page.fields {
            let app = crate::appearance::AppearanceStream::for_field(field);
            let body = format!(
                "<< /Type /XObject /Subtype /Form /BBox [0 0 612 792] /Length {} >>\nstream\n{}\nendstream",
                app.content.len(),
                app.content
            );
            let start = offset;
            offset += body.len() as u64 + 20; // obj wrapper overhead
            objects.push((obj_num, body));
            xref.push((obj_num, start));
            obj_num += 1;
        }
    }

    // Signature placeholder object.
    let sig_body =
        "<< /Type /Sig /Filter /Adobe.PPKLite /SubFilter /adbe.pkcs7.detached >>".to_string();
    objects.push((obj_num, sig_body));
    xref.push((obj_num, offset));
    obj_num += 1;

    Ok(UpdatePlan {
        update: IncrementalUpdate {
            objects,
            start_offset: doc.original_len,
            xref,
        },
        new_objects: (obj_num - 1000) as usize,
        valid: true,
    })
}

/// Serialize an incremental update to bytes appended to the original.
pub fn serialize_update(update: &IncrementalUpdate) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "%PDF-1.7 incremental\n% startxref at {}\n",
        update.start_offset
    ));
    for (num, body) in &update.objects {
        out.push_str(&format!("{} 0 obj\n{}\nendobj\n", num, body));
    }
    out.push_str("xref\n");
    out.push_str(&format!("0 {}\n", update.objects.len() + 1));
    out.push_str("0000000000 65535 f \n");
    for (num, off) in &update.xref {
        out.push_str(&format!("{:010} 00000 n \n", off));
        let _ = num;
    }
    out.push_str("trailer\n<< /Size ");
    out.push_str(&(update.objects.len() + 1000).to_string());
    out.push_str(" /Root 1 0 R /Prev ");
    out.push_str(&update.start_offset.to_string());
    out.push_str(" >>\nstartxref\n");
    out.push_str(&update.start_offset.to_string());
    out.push_str("\n%%EOF\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::{PlacedField, Rect};

    #[test]
    fn test_plan_and_serialize() {
        let mut doc = PdfDocument::new(1);
        doc.page_mut(1)
            .unwrap()
            .add_field(PlacedField::signature(
                Rect {
                    x: 50.0,
                    y: 700.0,
                    width: 200.0,
                    height: 30.0,
                },
                "Bob",
            ))
            .unwrap();
        doc.original_len = 1024;
        let plan = plan_update(&doc).unwrap();
        assert!(plan.valid);
        assert!(plan.new_objects >= 2); // appearance + sig dict
        let bytes = serialize_update(&plan.update);
        assert!(bytes.contains("%%EOF"));
        assert!(bytes.contains("stream"));
    }

    #[test]
    fn test_empty_doc_valid() {
        let doc = PdfDocument::new(1);
        let plan = plan_update(&doc).unwrap();
        assert_eq!(plan.new_objects, 1); // just sig dict
    }
}
