use tracedraw_core::{Color, Document, Fill, Layer, Rect, Shape, ShapeKind, Size};
use tracedraw_render::{render_page_image, render_whole_page_image, whole_page_area};

fn block(doc: &mut Document, rect: Rect) -> Shape {
    let mut s = Shape::new(
        doc.ids_mut().shape(),
        ShapeKind::Rect {
            rect,
            radius: 0.0,
            corners: None,
        },
    );
    s.fill = Fill::Solid(Color::rgb8(220, 15, 15));
    s.stroke = None;
    s
}

#[test]
fn thumbnails_frame_the_full_desktop_drawing_without_changing_the_paper() {
    let mut doc = Document::new("Poster", Size::new(210.0, 297.0));
    let page = doc.pages[0].id;
    let paper = Rect::new(0.0, 0.0, 210.0, 297.0);
    assert_eq!(whole_page_area(&doc, page), Some(paper));
    for rect in [
        Rect::new(30.0, 40.0, 130.0, 60.0),
        Rect::new(20.0, 100.0, 4020.0, 800.0),
        Rect::new(20.0, -1800.0, 4020.0, -1100.0),
        Rect::new(-4200.0, 2000.0, -3600.0, 2800.0),
    ] {
        let s = block(&mut doc, rect);
        doc.pages[0].layers[0].shapes = vec![s];
        assert_eq!(whole_page_area(&doc, page), Some(rect));
        let thumb = render_whole_page_image(&doc, page, 160.0).expect("thumbnail");
        assert_eq!(thumb.width().max(thumb.height()), 160);
        assert!(thumb.pixels().iter().any(|px| px.green() < 50));
        if rect.y1 < 0.0 || rect.x1 < 0.0 {
            let image = render_page_image(&doc, page, 25.4).expect("paper");
            assert!(image.pixels().iter().all(|px| px.green() == 255));
        }
    }
}

#[test]
fn thumbnails_ignore_guides_hidden_shapes_and_isolated_specks() {
    let mut doc = Document::new("Signs", Size::new(210.0, 297.0));
    let page = doc.pages[0].id;
    let local = Rect::new(250.0, 20.0, 430.0, 100.0);
    let sign = block(&mut doc, local);
    let speck = block(&mut doc, Rect::new(50000.0, 1.0, 50010.0, 11.0));
    let mut hidden = block(&mut doc, Rect::new(-2000.0, 0.0, 1000.0, 300.0));
    let mut guides = Layer::new(doc.ids_mut().layer(), "Guides");
    guides.guides = true;
    guides
        .shapes
        .push(block(&mut doc, Rect::new(-2100.0, 0.0, 1100.0, 300.0)));
    hidden.visible = false;
    doc.pages[0].layers[0].shapes = vec![sign, speck, hidden];
    doc.pages[0].layers.push(guides);
    assert_eq!(whole_page_area(&doc, page), Some(local));
    // The same outlier must be ignored with both objects far from the paper.
    let distant = Rect::new(2000.0, 20.0, 2180.0, 100.0);
    doc.pages[0].layers[0].shapes[0] = block(&mut doc, distant);
    assert_eq!(whole_page_area(&doc, page), Some(distant));

    doc.pages[0].layers[0].shapes[0] = block(&mut doc, local);
    let banner = block(&mut doc, Rect::new(2000.0, -1500.0, 6000.0, -800.0));
    doc.pages[0].layers[0].shapes[1] = banner;
    assert_eq!(
        whole_page_area(&doc, page),
        Some(Rect::new(250.0, -1500.0, 6000.0, 100.0))
    );
}
