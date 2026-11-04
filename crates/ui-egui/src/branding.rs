//! Host icons are decoded independently of the optional SVG image loader.

impl crate::Branding {
    pub(crate) fn show_icon(self, ui: &mut egui::Ui, size: f32) {
        let key = egui::Id::unique(("pdfcraft-host-icon", self.icon_png.as_ptr(), self.icon_png.len()));
        let texture = ui.ctx().data(|data| data.get_temp::<egui::TextureHandle>(key)).or_else(|| {
            let image = decode(self.icon_png)?;
            let texture = ui.ctx().load_texture("pdfcraft-host-icon", image, egui::TextureOptions::LINEAR);
            ui.ctx().data_mut(|data| data.insert_temp(key, texture.clone()));
            Some(texture)
        });
        if let Some(texture) = texture {
            ui.image((texture.id(), egui::vec2(size, size)));
        }
    }
}

fn decode(bytes: &[u8]) -> Option<egui::ColorImage> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16 | png::Transformations::ALPHA);
    let mut reader = decoder.read_info().ok()?;
    let (width, height) = reader.info().size();
    if width == 0 || height == 0 || width > 1024 || height > 1024 {
        return None;
    }
    let mut pixels = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut pixels).ok()?;
    let decoded = pixels.get(..info.buffer_size())?;
    let rgba = match info.color_type {
        png::ColorType::Rgba => decoded.to_vec(),
        png::ColorType::Rgb => decoded.as_chunks::<3>().0.iter().flat_map(|&[red, green, blue]| [red, green, blue, 255]).collect(),
        png::ColorType::GrayscaleAlpha => decoded.as_chunks::<2>().0.iter().flat_map(|&[gray, alpha]| [gray, gray, gray, alpha]).collect(),
        png::ColorType::Grayscale => decoded.iter().flat_map(|&gray| [gray, gray, gray, 255]).collect(),
        png::ColorType::Indexed => return None,
    };
    let expected = (width as usize).checked_mul(height as usize)?.checked_mul(4)?;
    (rgba.len() == expected).then(|| egui::ColorImage::from_rgba_unmultiplied([width as usize, height as usize], &rgba))
}

#[cfg(test)]
mod tests {
    #[test]
    fn host_rgb_icon_decodes_with_opaque_alpha() {
        let mut bytes = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut bytes, 1, 1);
            encoder.set_color(png::ColorType::Rgb);
            encoder.set_depth(png::BitDepth::Eight);
            encoder.write_header().unwrap().write_image_data(&[12, 34, 56]).unwrap();
        }
        let image = super::decode(&bytes).unwrap();
        assert_eq!(image.size, [1, 1]);
        assert_eq!(image.pixels, vec![egui::Color32::from_rgb(12, 34, 56)]);
    }

    #[test]
    fn invalid_host_icon_is_ignored() {
        assert!(super::decode(b"invalid png").is_none());
    }
}
