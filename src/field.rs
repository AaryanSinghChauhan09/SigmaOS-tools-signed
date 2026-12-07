//! Placed fields — signatures, text, dates on PDF pages.

/// Rectangle in PDF user-space coords (origin bottom-left, points).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    /// Left edge.
    pub x: f64,
    /// Bottom edge.
    pub y: f64,
    /// Width.
    pub width: f64,
    /// Height.
    pub height: f64,
}

impl Rect {
    /// Right edge.
    pub fn right(&self) -> f64 {
        self.x + self.width
    }
    /// Top edge.
    pub fn top(&self) -> f64 {
        self.y + self.height
    }
    /// Center point.
    pub fn center(&self) -> (f64, f64) {
        (self.x + self.width / 2.0, self.y + self.height / 2.0)
    }
    /// Whether point is inside rect.
    pub fn contains(&self, px: f64, py: f64) -> bool {
        px >= self.x && px <= self.right() && py >= self.y && py <= self.top()
    }
}

/// Field kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    /// Free text.
    Text,
    /// Signature (rendered name/script).
    Signature,
    /// Date stamp.
    Date,
    /// Checkbox.
    Checkbox,
}

/// Field value.
#[derive(Debug, Clone)]
pub enum FieldValue {
    /// Text content.
    Text(String),
    /// Signature content (name to render).
    Signature(String),
    /// Date (unix timestamp → formatted).
    Date(i64),
    /// Checked state.
    Checked(bool),
}

/// A placed field on a page.
#[derive(Debug, Clone)]
pub struct PlacedField {
    /// Field kind.
    pub kind: FieldKind,
    /// Value.
    pub value: FieldValue,
    /// Placement rect (PDF coords).
    pub rect: Rect,
    /// Font size in points.
    pub font_size: f64,
    /// Text color (RGB 0-1).
    pub color: (f64, f64, f64),
}

impl PlacedField {
    /// Text field constructor.
    pub fn text(rect: Rect, content: impl Into<String>) -> Self {
        Self {
            kind: FieldKind::Text,
            value: FieldValue::Text(content.into()),
            rect,
            font_size: 12.0,
            color: (0.0, 0.0, 0.0),
        }
    }

    /// Signature field constructor.
    pub fn signature(rect: Rect, name: impl Into<String>) -> Self {
        Self {
            kind: FieldKind::Signature,
            value: FieldValue::Signature(name.into()),
            rect,
            font_size: 18.0,
            color: (0.05, 0.2, 0.6),
        }
    }

    /// Date field constructor.
    pub fn date(rect: Rect, timestamp: i64) -> Self {
        Self {
            kind: FieldKind::Date,
            value: FieldValue::Date(timestamp),
            rect,
            font_size: 10.0,
            color: (0.3, 0.3, 0.3),
        }
    }

    /// The string to render for this field.
    pub fn render_text(&self) -> String {
        match &self.value {
            FieldValue::Text(s) | FieldValue::Signature(s) => s.clone(),
            FieldValue::Date(ts) => format_date(*ts),
            FieldValue::Checked(b) => {
                if *b {
                    "X".into()
                } else {
                    String::new()
                }
            }
        }
    }
}

/// Format unix timestamp as `YYYY-MM-DD` (UTC, no chrono dep).
pub fn format_date(ts: i64) -> String {
    // Days since epoch → civil date (Howard Hinnant algorithm).
    let days = ts.div_euclid(86400);
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rect_contains() {
        let r = Rect {
            x: 10.0,
            y: 10.0,
            width: 100.0,
            height: 20.0,
        };
        assert!(r.contains(50.0, 15.0));
        assert!(!r.contains(200.0, 15.0));
    }

    #[test]
    fn test_format_date() {
        assert_eq!(format_date(0), "1970-01-01");
        assert_eq!(format_date(1704067200), "2024-01-01");
    }
}
