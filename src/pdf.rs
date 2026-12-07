//! PDF document/page model — enough structure for signing tools.

use crate::field::{PlacedField, Rect};

/// PDF page size (points, default US Letter).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageSize {
    /// Width in points.
    pub width: f64,
    /// Height in points.
    pub height: f64,
}

impl Default for PageSize {
    fn default() -> Self {
        Self {
            width: 612.0,
            height: 792.0,
        }
    }
}

/// A PDF page.
#[derive(Debug, Clone)]
pub struct PdfPage {
    /// Page number (1-based).
    pub number: usize,
    /// Page size.
    pub size: PageSize,
    /// Placed fields on this page.
    pub fields: Vec<PlacedField>,
    /// Page rotation (0/90/180/270).
    pub rotation: u16,
}

impl PdfPage {
    /// New blank page.
    pub fn new(number: usize, size: PageSize) -> Self {
        Self {
            number,
            size,
            fields: Vec::new(),
            rotation: 0,
        }
    }

    /// Add a field, validating bounds.
    pub fn add_field(&mut self, field: PlacedField) -> Result<(), crate::SignedError> {
        let r = field.rect;
        if r.x < 0.0
            || r.y < 0.0
            || r.right() > self.size.width + 1.0
            || r.top() > self.size.height + 1.0
        {
            return Err(crate::SignedError::OutOfBounds(format!(
                "field rect {:?} exceeds page {}x{}",
                r, self.size.width, self.size.height
            )));
        }
        self.fields.push(field);
        Ok(())
    }

    /// Find field containing a point (hit-testing, topmost last).
    pub fn field_at(&self, x: f64, y: f64) -> Option<&PlacedField> {
        self.fields.iter().rev().find(|f| f.rect.contains(x, y))
    }
}

/// A PDF document (pages + metadata needed for incremental updates).
#[derive(Debug, Clone)]
pub struct PdfDocument {
    /// Pages in order.
    pub pages: Vec<PdfPage>,
    /// Producer string.
    pub producer: String,
    /// Original byte length (for incremental update xref offsets).
    pub original_len: u64,
}

impl PdfDocument {
    /// New document with given page count.
    pub fn new(pages: usize) -> Self {
        Self {
            pages: (1..=pages)
                .map(|n| PdfPage::new(n, PageSize::default()))
                .collect(),
            producer: "sigmaos-signed".into(),
            original_len: 0,
        }
    }

    /// Get page by number (1-based).
    pub fn page(&self, n: usize) -> Option<&PdfPage> {
        self.pages.iter().find(|p| p.number == n)
    }

    /// Mutable page access.
    pub fn page_mut(&mut self, n: usize) -> Option<&mut PdfPage> {
        self.pages.iter_mut().find(|p| p.number == n)
    }

    /// All fields across all pages.
    pub fn all_fields(&self) -> Vec<(&PdfPage, &PlacedField)> {
        let mut out = Vec::new();
        for p in &self.pages {
            for f in &p.fields {
                out.push((p, f));
            }
        }
        out
    }

    /// Count of placed fields.
    pub fn field_count(&self) -> usize {
        self.all_fields().len()
    }

    /// Validate all field placements.
    pub fn validate(&self) -> Result<(), crate::SignedError> {
        for p in &self.pages {
            for f in &p.fields {
                let r = f.rect;
                if r.x < 0.0 || r.y < 0.0 || r.right() > p.size.width || r.top() > p.size.height {
                    return Err(crate::SignedError::OutOfBounds(format!(
                        "page {} field out of bounds",
                        p.number
                    )));
                }
            }
        }
        Ok(())
    }
}

/// Helper: rect from two corner points (any order).
pub fn rect_from_points(x1: f64, y1: f64, x2: f64, y2: f64) -> Rect {
    Rect {
        x: x1.min(x2),
        y: y1.min(y2),
        width: (x2 - x1).abs(),
        height: (y2 - y1).abs(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::FieldKind;

    #[test]
    fn test_add_field_bounds() {
        let mut p = PdfPage::new(1, PageSize::default());
        let ok = PlacedField::text(
            Rect {
                x: 10.0,
                y: 10.0,
                width: 50.0,
                height: 12.0,
            },
            "hi",
        );
        assert!(p.add_field(ok).is_ok());
        let bad = PlacedField::text(
            Rect {
                x: 600.0,
                y: 700.0,
                width: 50.0,
                height: 12.0,
            },
            "x",
        );
        assert!(p.add_field(bad).is_err());
    }

    #[test]
    fn test_field_hit_test() {
        let mut p = PdfPage::new(1, PageSize::default());
        p.add_field(PlacedField::text(
            Rect {
                x: 10.0,
                y: 10.0,
                width: 50.0,
                height: 12.0,
            },
            "a",
        ))
        .unwrap();
        p.add_field(PlacedField::signature(
            Rect {
                x: 10.0,
                y: 10.0,
                width: 50.0,
                height: 12.0,
            },
            "b",
        ))
        .unwrap();
        // Topmost (last added) wins.
        let f = p.field_at(20.0, 15.0).unwrap();
        assert_eq!(f.kind, FieldKind::Signature);
    }
}
