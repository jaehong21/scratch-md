//! Read-only PDF pages for the folder grid and the reader. Called on background workers.
use gpui::RenderImage;
use hayro::{hayro_syntax::Pdf, vello_cpu::color::palette::css::WHITE};
use std::{path::Path, sync::Arc};

pub(crate) fn open(path: &Path) -> Option<Pdf> {
    let meta = std::fs::symlink_metadata(path).ok()?;
    if !meta.is_file() || meta.len() > 256 * 1024 * 1024 { return None }
    let bytes = std::fs::read(path).ok()?;
    std::panic::catch_unwind(|| {
        let pdf = Pdf::new(bytes).ok()?;
        (!pdf.pages().is_empty()).then_some(pdf)
    }).ok().flatten()
}

pub(crate) fn raster(pdf: &Pdf, index: usize, long: u32) -> Option<Arc<RenderImage>> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let page = pdf.pages().get(index)?;
        let (w, h) = page.render_dimensions();
        if !w.is_finite() || !h.is_finite() || w.min(h) <= 0. { return None }
        let scale = long.clamp(1, 3072) as f32 / w.max(h);
        if !scale.is_finite() || w.min(h) * scale < 1. { return None }
        let settings = hayro::PixmapSettings { x_scale: scale, y_scale: scale, bg_color: WHITE };
        let pixels = hayro::render(page, &hayro::RenderCache::new(), &Default::default(), &Default::default(), &settings);
        let mut data = pixels.data_as_u8_slice().to_vec();
        // GPUI takes premultiplied BGRA.
        for px in data.as_chunks_mut::<4>().0 { px.swap(0, 2); }
        let image = image::RgbaImage::from_raw(pixels.width().into(), pixels.height().into(), data)?;
        Some(Arc::new(RenderImage::new(vec![image::Frame::new(image)])))
    })).ok().flatten()
}
