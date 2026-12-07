//! Appearance stream generation — PDF content operators for a field.
//!
//! Generates a valid PDF content stream that draws the field's text
//! (BT/ET text object, Tf font, rg color, Td position) inside its rect.
//! This is what gets embedded as the field's appearance (`/AP /N`).

use crate::field::{FieldKind, PlacedField};

/// Text style for rendering.
#[derive(Debug, Clone)]
pub struct TextStyle {
    /// Font size (points).
    pub size: f64,
    /// Font name (e.g. `/Helv`).
    pub font: String,
    /// RGB color 0-1.
    pub color: (f64, f64, f64),
    /// Whether to draw a bounding box.
    pub border: bool,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            size: 12.0,
            font: "/Helv".into(),
            color: (0.0, 0.0, 0.0),
            border: false,
        }
    }
}

/// A generated appearance stream.
#[derive(Debug, Clone)]
pub struct AppearanceStream {
    /// The PDF content stream bytes.
    pub content: String,
    /// Bounding box `[x y w h]` in default user space.
    pub bbox: [f64; 4],
}

impl AppearanceStream {
    /// Generate appearance for a field.
    pub fn for_field(field: &PlacedField) -> Self {
        let style = TextStyle {
            size: field.font_size,
            color: field.color,
            ..Default::default()
        };
        Self::render(field, &style)
    }

    /// Render a field with explicit style.
    pub fn render(field: &PlacedField, style: &TextStyle) -> Self {
        let r = field.rect;
        let mut s = String::new();
        // Clip to rect.
        s.push_str(&format!(
            "q\n{} {} {} {} re W n\n",
            r.x, r.y, r.width, r.height
        ));
        // Optional border.
        if style.border {
            s.push_str("0 0 0 RG 0.5 w\n");
            s.push_str(&format!("{} {} {} {} re S\n", r.x, r.y, r.width, r.height));
        }
        // Text object.
        let text = escape_pdf_text(&field.render_text());
        let (cx, _cy) = r.center();
        // Baseline: center vertically, slight left pad.
        let baseline_y = r.y + r.height / 2.0 - style.size * 0.35;
        s.push_str("BT\n");
        s.push_str(&format!(
            "{} {} {} rg\n",
            style.color.0, style.color.1, style.color.2
        ));
        s.push_str(&format!("/F1 {} Tf\n", style.size));
        // Center text horizontally (approx: width = len * size * 0.5).
        let approx_w = text.chars().count() as f64 * style.size * 0.5;
        let tx = (cx - approx_w / 2.0).max(r.x + 2.0);
        s.push_str(&format!("1 0 0 1 {:.2} {:.2} Tm\n", tx, baseline_y));
        s.push_str(&format!("({}) Tj\n", text));
        s.push_str("ET\nQ\n");
        // Signature fields get a script-style underline.
        if field.kind == FieldKind::Signature {
            s.push_str(&format!(
                "q 0.05 0.2 0.6 RG 0.7 w {} {:.2} m {} {:.2} l S Q\n",
                r.x + 2.0,
                r.y + r.height * 0.25,
                r.right() - 2.0,
                r.y + r.height * 0.25
            ));
        }
        Self {
            content: s,
            bbox: [0.0, 0.0, 612.0, 792.0], // letter size default; caller adjusts
        }
    }
}

/// Escape text for PDF literal string `(...)`: `\`, `(`, `)`, newlines.
fn escape_pdf_text(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            _ => out.push(c),
        }
    }
    out
}

/// PDF-escape a string for use outside literal strings (dict values).
pub fn pdf_escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_ascii() && !c.is_ascii_control() {
            out.push(c);
        } else {
            out.push_str(&format!("\\{:03o}", c as u32));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::Rect;

    #[test]
    fn test_appearance_generates_valid_ops() {
        let f = PlacedField::signature(
            Rect {
                x: 50.0,
                y: 700.0,
                width: 200.0,
                height: 30.0,
            },
            "Alice",
        );
        let app = AppearanceStream::for_field(&f);
        assert!(app.content.contains("BT"));
        assert!(app.content.contains("ET"));
        assert!(app.content.contains("Tf"));
        assert!(app.content.contains("(Alice) Tj"));
        assert!(app.content.contains("re W n")); // clip
    }

    #[test]
    fn test_escape() {
        assert_eq!(escape_pdf_text("a(b)c\\d"), "a\\(b\\)c\\\\d");
    }

    #[test]
    fn test_date_field_text() {
        let f = PlacedField::date(
            Rect {
                x: 0.0,
                y: 0.0,
                width: 100.0,
                height: 20.0,
            },
            0,
        );
        assert_eq!(f.render_text(), "1970-01-01");
    }
}
