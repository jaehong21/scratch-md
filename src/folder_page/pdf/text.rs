//! A text layer in page coordinates. The PDF supplies the reading order and Unicode mapping.
use hayro::{hayro_interpret::{self as api, font::{Glyph, GlyphRun}, hayro_cmap::BfString, util::TransformExt},
    hayro_syntax::Pdf, kurbo::{BezPath, Rect, Shape}};

#[derive(Default)]
pub(super) struct Text {
    content: String,
    // UTF-8 byte offsets and normalized page bounds, in drawing order.
    glyphs: Vec<(usize, Rect)>,
}

impl<'a> api::Device<'a> for Text {
    fn draw_path(&mut self, _: &BezPath, _: api::DrawProps<'a>, _: &api::DrawMode) {}
    fn push_clip_path(&mut self, _: &api::ClipPath) {}
    fn push_transparency_group(&mut self, _: f32, _: Option<api::SoftMask<'a>>, _: api::BlendMode, _: bool, _: bool) {}
    fn draw_image(&mut self, _: api::Image<'a, '_>, _: api::ImageDrawProps<'a>) {}
    fn pop_clip(&mut self) {}
    fn pop_transparency_group(&mut self) {}

    fn draw_glyph_run(&mut self, run: &GlyphRun<'_, 'a>, props: api::DrawProps<'a>, _: &api::DrawMode) {
        for g in run.glyphs() {
            let Some(unicode) = g.as_unicode() else { continue };
            let m = props.transform * g.transform();
            let bounds = match &**g {
                Glyph::Outline(o) => m.transform_rect_bbox(o.outline().bounding_box()),
                Glyph::Type3(_) => Rect::ZERO,
            };
            if bounds.area() > 0. && bounds.is_finite() {
                if let Some((_, last)) = self.glyphs.last()
                    && bounds.x0 < last.x0 && bounds.y0 >= last.y1 { self.content.push('\n'); }
                self.glyphs.push((self.content.len(), bounds));
            }
            match unicode { BfString::Char(c) => self.content.push(c), BfString::String(s) => self.content.push_str(&s) }
        }
    }
}

impl Text {
    pub(super) fn read(pdf: &Pdf, index: usize) -> Self {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| Self::extract(pdf, index))).unwrap_or_default()
    }

    fn extract(pdf: &Pdf, index: usize) -> Self {
        let page = &pdf.pages()[index];
        let (w, h) = page.render_dimensions();
        if !w.is_finite() || !h.is_finite() || w.min(h) <= 0. { return Self::default() }
        let mut text = Self::default();
        let mut context = api::Context::new(page.initial_transform(true).to_kurbo(), Rect::new(0., 0., w as f64, h as f64),
            &api::InterpreterCache::new(), page.xref(), Default::default());
        api::interpret_page(page, &mut context, &mut text);
        for (_, r) in &mut text.glyphs {
            *r = Rect::new(r.x0 / w as f64, r.y0 / h as f64, r.x1 / w as f64, r.y1 / h as f64);
        }
        text
    }

    pub(super) fn matches(&self, needle: &str) -> Vec<(usize, usize)> {
        if needle.is_empty() { return vec![] }
        let mut letters = String::new();
        let mut offsets = vec![];
        for (i, c) in self.content.char_indices().filter(|(_, c)| !c.is_whitespace()) {
            letters.extend(c.to_lowercase());
            offsets.resize(letters.len(), i);
        }
        letters.match_indices(needle).filter_map(|(i, s)| {
            let first = self.glyphs.partition_point(|(b, _)| *b <= offsets[i]).checked_sub(1)?;
            let last = self.glyphs.partition_point(|(b, _)| *b <= offsets[i + s.len() - 1]).checked_sub(1)?;
            Some((first, last))
        }).collect()
    }

    pub(super) fn nearest(&self, x: f64, y: f64) -> Option<usize> {
        let distance = |r: Rect| (r.center().x - x).powi(2) + (r.center().y - y).powi(2) * 4.;
        self.glyphs.iter().enumerate().min_by(|(_, a), (_, b)| distance(a.1).total_cmp(&distance(b.1))).map(|(i, _)| i)
    }

    pub(super) fn selection(&self, a: usize, b: usize) -> Option<(&str, &[(usize, Rect)])> {
        let range = self.glyphs.get(a.min(b)..=a.max(b))?;
        let end = self.glyphs.get(a.max(b) + 1).map_or(self.content.len(), |g| g.0);
        Some((self.content[range[0].0..end].trim_end(), range))
    }
}
