//! Convert spreadsheet preview measurements to the document's millimetres.
use tracedraw_core::{
    Color, EdgeBorder, Fill, Point, Rect, Stroke, Table, TextAlign, TextSpan, VerticalAlign,
};
use tracedraw_io::xlsx::{Preview, PreviewFont};

fn solid([r, g, b]: [u8; 3]) -> Fill {
    Fill::Solid(Color::rgb8(r, g, b))
}

fn span(text: &str, font: Option<&PreviewFont>) -> TextSpan {
    let family = font.and_then(|f| f.family.as_deref()).unwrap_or("Arial");
    let size = font.and_then(|f| f.size_pt).unwrap_or(10.0);
    let mut s = TextSpan::new(text, family, size);
    if let Some(f) = font {
        s.bold = f.bold;
        s.italic = f.italic;
        s.underline = f.underline;
        if f.strike {
            s.strikethrough = tracedraw_core::LineStyle::SingleThin;
        }
        s.fill = f.color.map(solid);
    }
    s
}

const MM_PER_PIXEL: f64 = 25.4 / 96.0;

// Spreadsheet column widths are expressed in maximum digit advances
// of the Normal font. Round at 96 dpi, independently of the canvas zoom.
fn digit_width(font: Option<&PreviewFont>) -> f64 {
    let para = tracedraw_core::ParagraphStyle::default();
    let mut width = 0.0f64;
    for digit in '0'..='9' {
        let text = span(&digit.to_string(), font);
        let layout =
            tracedraw_text::fonts().layout(&tracedraw_core::document::text_outline::TextRequest {
                spans: &[text],
                frame: None,
                align: TextAlign::Left,
                para: &para,
                on_path: None,
            });
        width = width.max(layout.bounds.width());
    }
    let px = (width / MM_PER_PIXEL).round();
    if px.is_finite() && px >= 1.0 {
        px
    } else {
        7.0
    }
}

fn column_mm(width: Option<f64>, digit: f64) -> f64 {
    let px = match width {
        Some(w) => ((256.0 * w + (128.0 / digit).floor()) * digit / 256.0).floor(),
        None => 8.0 * digit + 5.0,
    };
    px.max(1.0) * MM_PER_PIXEL
}

pub(super) fn table(view: Preview, center: Point) -> Table {
    let (height, width) = (view.heights_pt.len(), view.widths.len());
    let digit = digit_width(
        view.fonts
            .get(view.normal_font)
            .or_else(|| view.fonts.first()),
    );
    let mut table = Table::new(
        Rect::new(0.0, 0.0, 1.0, 1.0),
        height as u32,
        width as u32,
        (!view.hide_grid).then(|| Stroke::hairline(Color::rgb8(212, 212, 212))),
    );
    table.padding = 0.0;
    table.col_widths = view.widths.iter().map(|w| column_mm(*w, digit)).collect();
    table.row_heights = view
        .heights_pt
        .iter()
        .map(|h| h.unwrap_or(15.0) * 25.4 / 72.0)
        .collect();
    table.refit();
    table.rect = table.rect + (center - table.rect.center());

    // Table::new starts with one cell per grid slot in row-major order.
    // Keep only the top-left cell of each non-overlapping merged region.
    let mut covered = vec![false; table.cells.len()];
    for [y, x, end, last] in view.merges {
        if end >= height || last >= width || y > end || x > last {
            continue;
        }
        if let Some(anchor) = table.cells.get_mut(y * width + x) {
            anchor.row_span = (end - y + 1) as u32;
            anchor.col_span = (last - x + 1) as u32;
        }
        for row in y..=end {
            let first = row * width + x + usize::from(row == y);
            if let Some(slots) = covered.get_mut(first..row * width + last + 1) {
                slots.fill(true);
            }
        }
    }
    table.cells.retain_mut(|cell| {
        let (r, c) = (cell.row as usize, cell.col as usize);
        if covered.get(r * width + c) == Some(&true) {
            return false;
        }
        let style_at = |row: usize, col: usize| {
            view.indices
                .get(row)
                .and_then(|v| v.get(col))
                .and_then(|i| view.styles.get(*i))
                .copied()
                .unwrap_or_default()
        };
        let borders_at = |row, col| view.borders.get(style_at(row, col).border);
        let style = style_at(r, c);
        cell.fill = style.fill.map(solid);
        cell.align = style.align.unwrap_or_else(|| {
            if view.numeric.contains(&(r, c)) {
                TextAlign::Right
            } else {
                TextAlign::Left
            }
        });
        cell.valign = style.valign.unwrap_or(VerticalAlign::Bottom);
        let last_row = r + cell.row_span as usize - 1;
        let last_col = c + cell.col_span as usize - 1;
        let edges = &mut cell.borders;
        if let Some(borders) = borders_at(r, c) {
            edges.clone_from(borders);
        }
        // A merged range can store its outline on the covered cells.
        if last_col > c || last_row > r {
            for col in c..=last_col {
                if edges.top == EdgeBorder::Table {
                    if let Some(b) = borders_at(r, col) {
                        edges.top.clone_from(&b.top);
                    }
                }
                if edges.bottom == EdgeBorder::Table {
                    if let Some(b) = borders_at(last_row, col) {
                        edges.bottom.clone_from(&b.bottom);
                    }
                }
            }
            for row in r..=last_row {
                if edges.left == EdgeBorder::Table {
                    if let Some(b) = borders_at(row, c) {
                        edges.left.clone_from(&b.left);
                    }
                }
                if edges.right == EdgeBorder::Table {
                    if let Some(b) = borders_at(row, last_col) {
                        edges.right.clone_from(&b.right);
                    }
                }
            }
        }
        if let Some(text) = view
            .rows
            .get(r)
            .and_then(|row| row.get(c))
            .filter(|s| !s.is_empty())
        {
            cell.text = vec![span(
                text,
                view.fonts.get(style.font).or_else(|| view.fonts.first()),
            )];
        }
        true
    });
    // A shared edge prefers the lower or right cell. Leave its default
    // intact when the opposite side carries an explicit border.
    if !view.hide_grid && table.cells.iter().any(|cell| cell.fill.is_some()) {
        let mut right = vec![false; covered.len()];
        let mut bottom = vec![false; covered.len()];
        for cell in &table.cells {
            let (r, c) = (cell.row as usize, cell.col as usize);
            let end = r + cell.row_span as usize;
            let last = c + cell.col_span as usize;
            if matches!(cell.borders.right, EdgeBorder::Stroke(_)) {
                for y in r..end {
                    if let Some(flag) = right.get_mut(y * width + last - 1) {
                        *flag = true;
                    }
                }
            }
            if matches!(cell.borders.bottom, EdgeBorder::Stroke(_)) {
                if let Some(flags) = bottom.get_mut((end - 1) * width + c..(end - 1) * width + last)
                {
                    flags.fill(true);
                }
            }
        }
        for cell in table.cells.iter_mut().filter(|cell| cell.fill.is_some()) {
            let (r, c) = (cell.row as usize, cell.col as usize);
            let b = &mut cell.borders;
            if b.left == EdgeBorder::Table
                && (c == 0
                    || !(r..r + cell.row_span as usize)
                        .any(|y| right.get(y * width + c - 1) == Some(&true)))
            {
                b.left = EdgeBorder::None;
            }
            if b.top == EdgeBorder::Table
                && (r == 0
                    || !(c..c + cell.col_span as usize)
                        .any(|x| bottom.get((r - 1) * width + x) == Some(&true)))
            {
                b.top = EdgeBorder::None;
            }
            if b.bottom == EdgeBorder::Table {
                b.bottom = EdgeBorder::None;
            }
            if b.right == EdgeBorder::Table {
                b.right = EdgeBorder::None;
            }
        }
    }
    table
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_merged_heading_uses_the_anchor_font_and_original_grid() {
        let mut view = Preview::default();
        view.rows = vec![
            vec!["Heading".into(), String::new()],
            vec![String::new(), String::new()],
        ];
        view.widths = vec![Some(10.0), Some(20.0)];
        view.heights_pt = vec![Some(24.0), Some(12.0)];
        view.fonts.push(PreviewFont {
            family: Some("Arial".into()),
            size_pt: Some(13.0),
            bold: true,
            italic: true,
            color: Some([10, 20, 30]),
            ..Default::default()
        });
        view.styles.push(tracedraw_io::xlsx::PreviewStyle {
            font: 0,
            fill: Some([40, 50, 60]),
            align: Some(TextAlign::Center),
            valign: Some(VerticalAlign::Center),
            ..Default::default()
        });
        view.styles.push(tracedraw_io::xlsx::PreviewStyle {
            border: 1,
            ..Default::default()
        });
        view.borders.push(Default::default());
        let line = EdgeBorder::Stroke(Box::new(Stroke::hairline(Color::BLACK)));
        view.borders.push(tracedraw_core::CellBorders {
            right: line.clone(),
            ..Default::default()
        });
        view.indices = vec![vec![0, 1], vec![1, 0]];
        view.numeric.insert((0, 0));
        view.merges.push([0, 0, 0, 1]);
        let t = table(view, Point::new(50.0, 40.0));
        assert_eq!(t.cells.len(), 3);
        assert_eq!(t.cells[0].align, TextAlign::Center);
        assert_eq!(t.cells[0].valign, VerticalAlign::Center);
        assert_eq!(t.cells[0].borders.right, line);
        assert_eq!(t.cells[0].borders.bottom, EdgeBorder::None);
        assert_eq!(t.cells[2].borders.left, EdgeBorder::Table);
        assert_eq!(t.cells[1].valign, VerticalAlign::Bottom);
        assert_eq!(t.cells[0].col_span, 2);
        assert_eq!(t.cells[0].fill, Some(solid([40, 50, 60])));
        let s = &t.cells[0].text[0];
        assert_eq!(s.font_family, "Arial");
        assert_eq!(s.size_pt, 13.0);
        assert!(s.bold && s.italic);
        assert_eq!(s.fill, Some(solid([10, 20, 30])));
        assert!((t.rect.height() - 12.7).abs() < 1e-8);
        assert!((t.col_widths[1] - 2.0 * t.col_widths[0]).abs() < 1e-8);
        assert!((column_mm(Some(9.140625), 7.0) - 64.0 * MM_PER_PIXEL).abs() < 1e-8);
    }
}
