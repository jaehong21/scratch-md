//! A read-only PDF tab. Page pixels and glyphs are loaded on background workers.
use crate::design::{Button, color};
use crate::l10n::tr;
use crate::ui::TipExt;
use gpui::*;
use hayro::hayro_syntax::Pdf;
use crate::pictures::pdf::{open, raster};
use std::{collections::HashMap, path::PathBuf, sync::Arc};
mod text;
use text::Text;
use crate::design::{Input, Field, FieldSize, input::TextFieldEvent};

struct PageImage {
    text: Text,
    size: u32,
    image: Option<Arc<RenderImage>>,
}

pub(crate) struct Reader {
    path: PathBuf,
    doc: Option<Arc<Pdf>>,
    failed: bool,
    ratios: Vec<f32>,
    pages: HashMap<usize, PageImage>,
    busy: bool,
    scroll: ScrollHandle,
    zoom: f32,
    jump: Option<usize>,
    focus: FocusHandle,
    search: Entity<Input>,
    matches: Vec<(usize, usize, usize, f32)>,
    match_y: Option<f32>,
    active: usize,
    selection: Option<(usize, usize, usize)>,
    search_job: Option<Task<()>>,
}

impl Reader {
    pub(crate) fn new(path: PathBuf, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| Input::new(tr("查找", "Find"), window, cx));
        cx.subscribe(&search, |s, input, event, cx| {
            match event {
                TextFieldEvent::Changed | TextFieldEvent::Cancel => {
                    s.matches.clear();
                    s.selection = None;
                    s.search_job = None;
                    s.active = 0;
                    if matches!(event, TextFieldEvent::Changed) {
                        let query = input.read(cx).text.clone();
                        s.find(&query, cx);
                    }
                }
                TextFieldEvent::Submit | TextFieldEvent::ShiftSubmit if !s.matches.is_empty() => {
                    let n = s.matches.len();
                    s.active = (s.active + if matches!(event, TextFieldEvent::Submit) { 1 } else { n - 1 }) % n;
                    s.show_match();
                }
                _ => {}
            }
            cx.notify();
        }).detach();
        let source = path.clone();
        let read = cx.background_executor().spawn(async move {
            let doc = open(&source)?;
            let ratios = doc.pages().iter().map(|page| {
                let (w, h) = page.render_dimensions();
                let ratio = h / w;
                if ratio.is_finite() { ratio.clamp(0.05, 20.) } else { 1. }
            }).collect();
            Some((Arc::new(doc), ratios))
        });
        cx.spawn(async move |this, cx| {
            let result = read.await;
            let _ = this.update(cx, |reader, cx| {
                if let Some((doc, ratios)) = result {
                    reader.doc = Some(doc);
                    reader.ratios = ratios;
                    let query = reader.search.read(cx).text.clone();
                    reader.find(&query, cx);
                } else { reader.failed = true; }
                cx.notify();
            });
        }).detach();
        cx.on_release(|reader, cx| {
            for image in reader.pages.drain().filter_map(|(_, p)| p.image) { cx.drop_image(image, None); }
        }).detach();
        Self { path, doc: None, failed: false, ratios: vec![], pages: HashMap::new(), busy: false,
            focus: cx.focus_handle(), search, matches: vec![], active: 0, selection: None, search_job: None, match_y: None,
            scroll: ScrollHandle::new(), zoom: 1., jump: None }
    }

    pub(crate) fn focus_find(&self, window: &mut Window, cx: &mut App) {
        self.search.update(cx, |field, cx| field.select_all_text(cx));
        window.focus(&self.search.focus_handle(cx), cx);
    }

    fn show_match(&mut self) {
        if let Some(&(i, a, b, y)) = self.matches.get(self.active) {
            self.selection = Some((i, a, b));
            self.jump = Some(i);
            self.match_y = Some(y);
        }
    }

    fn find(&mut self, query: &str, cx: &mut Context<Self>) {
        let Some(doc) = self.doc.clone() else { return };
        let needle: String = query.to_lowercase().chars().filter(|c| !c.is_whitespace()).collect();
        if needle.is_empty() { return }
        self.search_job = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(std::time::Duration::from_millis(220)).await;
            // Yield between pages so a revised query or a closed tab cancels remaining work.
            let needle = Arc::new(needle);
            for i in 0..doc.pages().len() {
                let (doc, needle) = (doc.clone(), needle.clone());
                let hits = cx.background_executor().spawn(async move {
                    let text = Text::read(&doc, i);
                    text.matches(&needle).into_iter().filter_map(|(a, b)| {
                        let (_, glyphs) = text.selection(a, b)?;
                        Some((i, a, b, glyphs.first()?.1.y0 as f32))
                    }).collect::<Vec<_>>()
                }).await;
                if hits.is_empty() { continue }
                if this.update(cx, |reader, cx| {
                    let first = reader.matches.is_empty();
                    reader.matches.extend(hits);
                    if first { reader.show_match(); }
                    cx.notify();
                }).is_err() { break }
            }
        }));
    }

    fn pick(&mut self, pos: Point<Pixels>, extend: bool, cx: &mut Context<Self>) {
        let bounds = self.scroll.bounds();
        let local = pos - bounds.origin - self.scroll.offset();
        let width = (f32::from(bounds.size.width) - 40.).max(200.) * self.zoom;
        let left = ((f32::from(bounds.size.width) - width) / 2.).max(20.);
        let mut y = f32::from(local.y) - 16.;
        for (i, &ratio) in self.ratios.iter().enumerate() {
            if y >= 0. && y < width * ratio {
                if let Some(p) = self.pages.get(&i)
                    && let Some(g) = p.text.nearest(((f32::from(local.x) - left) / width) as f64, (y / (width * ratio)) as f64) {
                    let a = self.selection.filter(|s| extend && s.0 == i).map_or(g, |s| s.1);
                    self.selection = Some((i, a, g));
                    cx.notify();
                }
                break
            }
            y -= width * ratio + 16.;
        }
    }

    // One worker per reader. After completing a page, pick the next from the current viewport.
    fn request(&mut self, i: usize, size: u32, cx: &mut Context<Self>) {
        if self.busy || self.pages.get(&i).is_some_and(|p| p.size == size) { return }
        let Some(doc) = self.doc.clone() else { return };
        self.busy = true;
        let job = cx.background_executor().spawn(async move { (raster(&doc, i, size), Text::read(&doc, i)) });
        cx.spawn(async move |this, cx| {
            let (image, text) = job.await;
            let _ = this.update(cx, |reader, cx| {
                reader.busy = false;
                if let Some(old) = reader.pages.insert(i, PageImage { size, image, text }).and_then(|p| p.image) {
                    cx.defer(move |cx| cx.drop_image(old, None));
                }
                cx.notify();
            });
        }).detach();
    }
}

impl Render for Reader {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = self.scroll.bounds().size;
        if viewport.width == px(0.) { window.request_animation_frame(); }
        let width = (f32::from(viewport.width) - 40.).max(200.) * self.zoom;
        let height = f32::from(viewport.height).max(1.);
        let mut y = 16.;
        let offsets: Vec<_> = self.ratios.iter().map(|&ratio| {
            let top = y;
            y += width * ratio + 16.;
            top
        }).collect();
        let count = offsets.len();
        if let Some(i) = self.jump.take() && let Some(top) = offsets.get(i) {
            let dy = self.match_y.take().map_or(0., |y| (y * width * self.ratios[i] - height * 0.25).max(0.));
            self.scroll.set_offset(point(px(0.), px(16. - top - dy)));
        }
        let start = f32::from(-self.scroll.offset().y);
        let page = offsets.partition_point(|&top| top <= start + height * 0.35).saturating_sub(1);
        let path = self.path.clone();
        let zoom = self.zoom;
        if self.search.read(cx).placeholder().as_ref() != tr("查找", "Find") {
            self.search.update(cx, |input, cx| input.set_placeholder(tr("查找", "Find"), cx));
        }
        let controls = div().flex_none().flex().items_center().justify_center().gap(px(4.)).pb(px(8.)).text_size(px(13.))
            .child(Button::ghost("pdf-prev").icon("chevron-left").tip(tr("上一页", "Previous page"), None).disabled(page == 0)
                .on_click(cx.listener(move |s, _, _, cx| { s.jump = Some(page.saturating_sub(1)); cx.notify(); })))
            .child(format!("{} / {count}", (page + 1).min(count)))
            .child(Button::ghost("pdf-next").icon("chevron-right").tip(tr("下一页", "Next page"), None).disabled(page + 1 >= count)
                .on_click(cx.listener(move |s, _, _, cx| { s.jump = Some(page + 1); cx.notify(); })))
            .child(Button::ghost("pdf-out").icon("minus").tip(tr("缩小", "Zoom out"), None).disabled(zoom <= 0.5)
                .on_click(cx.listener(move |s, _, _, cx| { s.zoom -= 0.25; s.jump = Some(page); cx.notify(); })))
            .child(Button::ghost("pdf-fit").label(format!("{:.0}%", zoom * 100.)).tip(tr("适合宽度", "Fit width"), None)
                .on_click(cx.listener(move |s, _, _, cx| { s.zoom = 1.; s.jump = Some(page); cx.notify(); })))
            .child(Button::ghost("pdf-in").icon("plus").tip(tr("放大", "Zoom in"), None).disabled(zoom >= 3.)
                .on_click(cx.listener(move |s, _, _, cx| { s.zoom += 0.25; s.jump = Some(page); cx.notify(); })))
            .child(Field::new("pdf-find").sized(FieldSize::Sm).w(px(148.)).child(div().flex_1().min_w_0().child(self.search.clone())))
            .children((!self.search.read(cx).text.is_empty()).then(|| format!("{}/{}", (self.active + 1).min(self.matches.len()), self.matches.len())))
            .child(Button::ghost("pdf-open").label(tr("用默认应用打开", "Open in default app"))
                .on_click(move |_, _, cx| cx.open_with_system(&path)));
        let first = offsets.partition_point(|&top| top <= start).saturating_sub(1);
        let end = offsets.partition_point(|&top| top < start + height);
        self.pages.retain(|&i, p| {
            if (first.saturating_sub(1)..=end).contains(&i) { return true }
            if let Some(im) = p.image.take() { cx.defer(move |cx| cx.drop_image(im, None)); }
            false
        });
        let mut body = div().relative().flex_none().w(px(width + 40.)).min_w_full().h(px(y));
        let error = tr("无法预览 PDF", "Cannot preview PDF");
        if self.failed { body = body.pt(px(40.)).text_center().child(error); }
        for (i, &top) in offsets.iter().enumerate().take(end).skip(first) {
            let h = width * self.ratios[i];
            let size = ((width.max(h) * window.scale_factor()) as u32).clamp(1, 3072);
            self.request(i, size, cx);
            let mut sheet = div().relative().w(px(width)).h(px(h)).bg(white()).shadow(crate::design::shadow::sheet());
            if let Some(p) = self.pages.get(&i) {
                sheet = match &p.image {
                    Some(im) => sheet.child(img(im.clone()).size_full().object_fit(ObjectFit::Contain)),
                    None => sheet.bg(color::background()).text_center().child(error),
                };
                if let Some((_, a, b)) = self.selection.filter(|s| s.0 == i)
                    && let Some((_, glyphs)) = p.text.selection(a, b) {
                    sheet = sheet.children(glyphs.iter().map(|(_, r)| div().absolute()
                        .left(px(width * r.x0 as f32)).top(px(h * r.y0 as f32))
                        .w(px(width * r.width() as f32)).h(px(h * r.height() as f32)).bg(color::selection())));
                }
            }
            body = body.child(div().absolute().top(px(top)).w_full().flex().justify_center().child(sheet));
        }
        div().flex_1().min_h_0().flex().flex_col().child(controls)
            .child(div().id("pdf-scroll").flex_1().min_h_0().bg(color::muted()).overflow_scroll().track_scroll(&self.scroll)
                .track_focus(&self.focus).key_context("PdfReader").cursor_text()
                .on_mouse_down(MouseButton::Left, cx.listener(|s, ev: &MouseDownEvent, window, cx| {
                    window.focus(&s.focus, cx);
                    s.pick(ev.position, false, cx);
                }))
                .on_mouse_move(cx.listener(|s, ev: &MouseMoveEvent, _, cx| {
                    if ev.pressed_button == Some(MouseButton::Left) { s.pick(ev.position, true, cx); }
                }))
                .on_action(cx.listener(|s, _: &crate::editor::keymap::Copy, _, cx| {
                    if let Some((i, a, b)) = s.selection && let Some((text, _)) = s.pages.get(&i).and_then(|p| p.text.selection(a, b)) {
                        crate::clipboard::write_text(text.to_owned(), cx);
                    }
                }))
                .on_scroll(cx.listener(|_, _, _, cx| cx.notify())).child(body))
    }
}

#[cfg(test)]
mod tests {
    use super::{Pdf, Text, raster};

    #[test]
    fn scratch_pdf_renders_and_finds_text() {
        let stream = "BT /F1 16 Tf 12 36 Td (Hello PDF) Tj ET";
        let objects = [
            "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
            "<< /Type /Pages /Count 1 /Kids [3 0 R] >>".into(),
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 120 80] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>".into(),
            "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".into(),
            format!("<< /Length {} >>\nstream\n{stream}\nendstream", stream.len()),
        ];
        let mut data = String::from("%PDF-1.4\n");
        let mut xref = String::from("xref\n0 6\n0000000000 65535 f \n");
        for (i, object) in objects.iter().enumerate() {
            xref.push_str(&format!("{:010} 00000 n \n", data.len()));
            data.push_str(&format!("{} 0 obj\n{object}\nendobj\n", i + 1));
        }
        data.push_str(&format!("{xref}trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n", data.len()));
        let pdf = Pdf::new(data.into_bytes()).unwrap();
        assert!(raster(&pdf, 0, 360).is_some());
        assert!(raster(&pdf, 1, 360).is_none());
        let text = Text::read(&pdf, 0);
        let hits = text.matches("pdf");
        assert_eq!(hits.len(), 1);
        let (a, b) = hits[0];
        assert_eq!(text.selection(b, a).unwrap().0, "PDF");
    }
}
