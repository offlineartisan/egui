use ecolor::linear_f32_from_linear_u8;
use emath::Vec2;

use crate::{Color32, textures::TextureOptions};
use alloc::sync::Arc;

/// An image stored in RAM.
///
/// To load an image file, see [`ColorImage::from_rgba_unmultiplied`].
///
/// This is currently an enum with only one variant, but more image types may be added in the future.
///
/// See also: [`ColorImage`].
#[derive(Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub enum ImageData {
    /// RGBA image.
    Color(Arc<ColorImage>),
}

impl ImageData {
    /// Image resolution in texels.
    #[inline]
    pub fn resolution(&self) -> [usize; 2] {
        match self {
            Self::Color(image) => image.resolution,
        }
    }

    #[deprecated = "Renamed 'resolution'"]
    pub fn size(&self) -> [usize; 2] {
        self.resolution()
    }

    /// Image width in texels.
    pub fn width(&self) -> usize {
        self.resolution()[0]
    }

    /// Image height in texels.
    pub fn height(&self) -> usize {
        self.resolution()[1]
    }

    pub fn bytes_per_pixel(&self) -> usize {
        match self {
            Self::Color(_) => 4,
        }
    }
}

// ----------------------------------------------------------------------------

/// A 2D RGBA color image in RAM.
#[derive(Clone, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub struct ColorImage {
    /// width, height in texels.
    resolution: [usize; 2],

    /// Size of the original SVG image (if any), or just the texel resolution of the image.
    source_size: Vec2,

    /// The pixels, row by row, from top to bottom.
    pixels: Vec<Color32>,
}

impl ColorImage {
    /// Create an image from the given pixels, row by row, from top to bottom.
    ///
    /// Panics if `resolution[0] * resolution[1] != pixels.len()`.
    pub fn new(resolution: [usize; 2], pixels: Vec<Color32>) -> Self {
        assert!(
            resolution[0] * resolution[1] == pixels.len(),
            "resolution: {resolution:?}, pixels.len(): {}",
            pixels.len()
        );
        Self {
            resolution,
            source_size: Vec2::new(resolution[0] as f32, resolution[1] as f32),
            pixels,
        }
    }

    /// Create an image filled with the given color.
    pub fn filled(resolution: [usize; 2], color: Color32) -> Self {
        Self::new(resolution, vec![color; resolution[0] * resolution[1]])
    }

    /// Create a [`ColorImage`] from flat un-multiplied RGBA data.
    ///
    /// This is usually what you want to use after having loaded an image file.
    ///
    /// Panics if `resolution[0] * resolution[1] * 4 != rgba.len()`.
    ///
    /// ## Example using the [`image`](crates.io/crates/image) crate:
    /// ``` ignore
    /// fn load_image_from_path(path: &std::path::Path) -> Result<egui::ColorImage, image::ImageError> {
    ///     let image = image::io::Reader::open(path)?.decode()?;
    ///     let resolution = [image.width() as _, image.height() as _];
    ///     let image_buffer = image.to_rgba8();
    ///     let pixels = image_buffer.as_flat_samples();
    ///     Ok(egui::ColorImage::from_rgba_unmultiplied(
    ///         resolution,
    ///         pixels.as_slice(),
    ///     ))
    /// }
    ///
    /// fn load_image_from_memory(image_data: &[u8]) -> Result<ColorImage, image::ImageError> {
    ///     let image = image::load_from_memory(image_data)?;
    ///     let resolution = [image.width() as _, image.height() as _];
    ///     let image_buffer = image.to_rgba8();
    ///     let pixels = image_buffer.as_flat_samples();
    ///     Ok(ColorImage::from_rgba_unmultiplied(
    ///         resolution,
    ///         pixels.as_slice(),
    ///     ))
    /// }
    /// ```
    pub fn from_rgba_unmultiplied(resolution: [usize; 2], rgba: &[u8]) -> Self {
        assert_eq!(
            resolution[0] * resolution[1] * 4,
            rgba.len(),
            "resolution: {:?}, rgba.len(): {}",
            resolution,
            rgba.len()
        );
        #[cfg(any(
            all(target_arch = "x86_64", target_feature = "sse2"),
            all(
                target_arch = "aarch64",
                target_feature = "neon",
                target_endian = "little"
            )
        ))]
        let pixels = {
            let mut pixels = vec![Color32::TRANSPARENT; resolution[0] * resolution[1]];
            premultiply_rgba_slice(rgba, &mut pixels);
            pixels
        };
        #[cfg(not(any(
            all(target_arch = "x86_64", target_feature = "sse2"),
            all(
                target_arch = "aarch64",
                target_feature = "neon",
                target_endian = "little"
            )
        )))]
        let pixels = rgba
            .chunks_exact(4)
            .map(|p| Color32::from_rgba_unmultiplied(p[0], p[1], p[2], p[3]))
            .collect();
        Self::new(resolution, pixels)
    }

    pub fn from_rgba_premultiplied(resolution: [usize; 2], rgba: &[u8]) -> Self {
        assert_eq!(
            resolution[0] * resolution[1] * 4,
            rgba.len(),
            "resolution: {:?}, rgba.len(): {}",
            resolution,
            rgba.len()
        );
        let pixels = rgba
            .chunks_exact(4)
            .map(|p| Color32::from_rgba_premultiplied(p[0], p[1], p[2], p[3]))
            .collect();
        Self::new(resolution, pixels)
    }

    /// Create a [`ColorImage`] from flat opaque gray data.
    ///
    /// Panics if `resolution[0] * resolution[1] != gray.len()`.
    pub fn from_gray(resolution: [usize; 2], gray: &[u8]) -> Self {
        assert_eq!(
            resolution[0] * resolution[1],
            gray.len(),
            "resolution: {:?}, gray.len(): {}",
            resolution,
            gray.len()
        );
        let pixels = gray.iter().map(|p| Color32::from_gray(*p)).collect();
        Self::new(resolution, pixels)
    }

    /// Alternative method to `from_gray`.
    /// Create a [`ColorImage`] from iterator over flat opaque gray data.
    ///
    /// Panics if `resolution[0] * resolution[1] != gray_iter.len()`.
    #[doc(alias = "from_grey_iter")]
    pub fn from_gray_iter(resolution: [usize; 2], gray_iter: impl Iterator<Item = u8>) -> Self {
        let pixels: Vec<_> = gray_iter.map(Color32::from_gray).collect();
        assert_eq!(
            resolution[0] * resolution[1],
            pixels.len(),
            "resolution: {:?}, pixels.len(): {}",
            resolution,
            pixels.len()
        );
        Self::new(resolution, pixels)
    }

    /// A view of the underlying data as `&[u8]`
    #[cfg(feature = "bytemuck")]
    pub fn as_raw(&self) -> &[u8] {
        bytemuck::cast_slice(&self.pixels)
    }

    /// A view of the underlying data as `&mut [u8]`
    #[cfg(feature = "bytemuck")]
    pub fn as_raw_mut(&mut self) -> &mut [u8] {
        bytemuck::cast_slice_mut(&mut self.pixels)
    }

    /// Create a [`ColorImage`] from flat RGB data.
    ///
    /// This is what you want to use after having loaded an image file (and if
    /// you are ignoring the alpha channel - considering it to always be 0xff)
    ///
    /// Panics if `resolution[0] * resolution[1] * 3 != rgb.len()`.
    pub fn from_rgb(resolution: [usize; 2], rgb: &[u8]) -> Self {
        assert_eq!(
            resolution[0] * resolution[1] * 3,
            rgb.len(),
            "resolution: {:?}, rgb.len(): {}",
            resolution,
            rgb.len()
        );
        let pixels = rgb
            .chunks_exact(3)
            .map(|p| Color32::from_rgb(p[0], p[1], p[2]))
            .collect();
        Self::new(resolution, pixels)
    }

    /// An example color image, useful for tests.
    pub fn example() -> Self {
        let width = 128;
        let height = 64;
        let mut img = Self::filled([width, height], Color32::TRANSPARENT);
        for y in 0..height {
            for x in 0..width {
                let h = x as f32 / width as f32;
                let s = 1.0;
                let v = 1.0;
                let a = y as f32 / height as f32;
                img[(x, y)] = crate::Hsva { h, s, v, a }.into();
            }
        }
        img
    }

    /// Set the source size of e.g. the original SVG image.
    #[inline]
    pub fn with_source_size(mut self, source_size: Vec2) -> Self {
        self.source_size = source_size;
        self
    }

    /// Image resolution in texels.
    #[inline]
    pub fn resolution(&self) -> [usize; 2] {
        self.resolution
    }

    #[deprecated = "Renamed 'resolution'"]
    pub fn size(&self) -> [usize; 2] {
        self.resolution()
    }

    /// Image width in texels.
    #[inline]
    pub fn width(&self) -> usize {
        self.resolution[0]
    }

    /// Image height in texels.
    #[inline]
    pub fn height(&self) -> usize {
        self.resolution[1]
    }

    /// The pixels in the image, row-major.
    #[inline]
    pub fn pixels(&self) -> &[Color32] {
        &self.pixels
    }

    /// The pixels in the image, row-major.
    #[inline]
    pub fn pixels_mut(&mut self) -> &mut [Color32] {
        &mut self.pixels
    }

    /// Size of the original SVG image (if any), or just the texel resolution of the image.
    #[inline]
    pub fn source_size(&self) -> Vec2 {
        self.source_size
    }

    /// Double the height until it is larger than `required_height`,
    /// filling new rows with transparent pixels.
    ///
    /// Returns `true` if the image grew.
    pub(crate) fn grow_to_min_height(&mut self, required_height: usize) -> bool {
        while required_height >= self.height() {
            self.resolution[1] *= 2;
        }

        let num_pixels = self.width() * self.height();
        if self.pixels.len() < num_pixels {
            self.pixels.resize(num_pixels, Color32::TRANSPARENT);
            true
        } else {
            false
        }
    }

    /// Create a new image from a patch of the current image.
    ///
    /// This method is especially convenient for screenshotting a part of the app
    /// since `region` can be interpreted as screen coordinates of the entire screenshot if `pixels_per_point` is provided for the native application.
    /// The floats of [`emath::Rect`] are cast to usize, rounding them down in order to interpret them as indices to the image data.
    ///
    /// Panics if `region.min.x > region.max.x || region.min.y > region.max.y`, or if a region larger than the image is passed.
    pub fn region(&self, region: &emath::Rect, pixels_per_point: Option<f32>) -> Self {
        let pixels_per_point = pixels_per_point.unwrap_or(1.0);
        let min_x = (region.min.x * pixels_per_point) as usize;
        let max_x = (region.max.x * pixels_per_point) as usize;
        let min_y = (region.min.y * pixels_per_point) as usize;
        let max_y = (region.max.y * pixels_per_point) as usize;
        assert!(
            min_x <= max_x && min_y <= max_y,
            "Screenshot region is invalid: {region:?}"
        );
        let width = max_x - min_x;
        let height = max_y - min_y;
        let mut output = Vec::with_capacity(width * height);
        let row_stride = self.resolution[0];

        for row in min_y..max_y {
            output.extend_from_slice(
                &self.pixels[row * row_stride + min_x..row * row_stride + max_x],
            );
        }
        Self::new([width, height], output)
    }

    /// Clone a sub-region as a new image.
    pub fn region_by_pixels(&self, [x, y]: [usize; 2], [w, h]: [usize; 2]) -> Self {
        assert!(
            x + w <= self.width(),
            "x + w should be <= self.width(), but x: {}, w: {}, width: {}",
            x,
            w,
            self.width()
        );
        assert!(
            y + h <= self.height(),
            "y + h should be <= self.height(), but y: {}, h: {}, height: {}",
            y,
            h,
            self.height()
        );

        let mut pixels = Vec::with_capacity(w * h);
        for y in y..y + h {
            let offset = y * self.width() + x;
            pixels.extend(&self.pixels[offset..(offset + w)]);
        }
        assert_eq!(
            pixels.len(),
            w * h,
            "pixels.len should be w * h, but got {}",
            pixels.len()
        );
        Self::new([w, h], pixels)
    }
}

impl core::ops::Index<(usize, usize)> for ColorImage {
    type Output = Color32;

    #[inline]
    fn index(&self, (x, y): (usize, usize)) -> &Color32 {
        let [w, h] = self.resolution;
        assert!(x < w && y < h, "x: {x}, y: {y}, w: {w}, h: {h}");
        &self.pixels[y * w + x]
    }
}

impl core::ops::IndexMut<(usize, usize)> for ColorImage {
    #[inline]
    fn index_mut(&mut self, (x, y): (usize, usize)) -> &mut Color32 {
        let [w, h] = self.resolution;
        assert!(x < w && y < h, "x: {x}, y: {y}, w: {w}, h: {h}");
        &mut self.pixels[y * w + x]
    }
}

impl From<ColorImage> for ImageData {
    #[inline(always)]
    fn from(image: ColorImage) -> Self {
        Self::Color(Arc::new(image))
    }
}

impl From<Arc<ColorImage>> for ImageData {
    #[inline]
    fn from(image: Arc<ColorImage>) -> Self {
        Self::Color(image)
    }
}

impl core::fmt::Debug for ColorImage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("ColorImage")
            .field("resolution", &self.resolution)
            .field("pixel-count", &self.pixels.len())
            .finish_non_exhaustive()
    }
}

// ----------------------------------------------------------------------------

/// How to convert font coverage values into alpha and color values.
///
/// epaint stores all glyphs in the font atlas as white (with varying opacity),
/// so that egui can reuse the same glyph for different text colors
/// (with a simple color multiplication in the shader).
///
/// Because of this simplification, we need to apply a non-linear
/// ramp to the glyph colors before writing them into the font atlas,
/// as a way to compensate.
///
/// This whole thing is less than rigorous.
///
/// It would be better to either render all text colors into the font atlas
/// (which would require more atlas space, but would allow for more accurate rendering of colored text and emojis),
/// or do the color compensation in the shader, based on the active text color.
///
/// When experimenting, use <https://fonts.google.com/specimen/Ubuntu> to compare to a ground truth.
///
/// See <https://hikogui.org/2022/10/24/the-trouble-with-anti-aliasing.html> for related analysis.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub enum FontColorTransferFunction {
    /// Use the raw RGBA values from the font rasterizer, without any conversion.
    ///
    /// This is the required mode for colored emojis etc.
    ///
    /// This mode looks good for black-on-white text, i.e. light mode.
    Off,

    /// `alpha = coverage^gamma`.
    ///
    /// Gamma=1 looks good for black-on-white text, i.e. light mode.
    Gamma(f32),

    /// `alpha = 2 * coverage - coverage^2`
    ///
    /// This looks good for white-on-black text, i.e. dark mode.
    ///
    /// Very similar to a gamma of 0.5, but produces sharper text.
    /// See <https://www.desmos.com/calculator/w0ndf5blmn> for a comparison to gamma=0.5.
    #[default]
    TwoCoverageMinusCoverageSq,
}

impl FontColorTransferFunction {
    /// A good-looking default for light mode (black-on-white text).
    pub const LIGHT_MODE_DEFAULT: Self = Self::Off;

    /// A good-looking default for dark mode (white-on-black text).
    pub const DARK_MODE_DEFAULT: Self = Self::TwoCoverageMinusCoverageSq;

    /// How to convert a white color written by the font rasterizer
    /// into a color to be written into the font atlas.
    #[inline(always)]
    pub fn to_atlas_color(self, input_color: Color32) -> Color32 {
        match self {
            Self::Off | Self::Gamma(1.0) => input_color,

            Self::Gamma(gamma) => {
                let coverage = linear_f32_from_linear_u8(input_color.a());
                let alpha = coverage.powf(gamma);
                Color32::from_white_alpha(ecolor::linear_u8_from_linear_f32(alpha))
            }

            Self::TwoCoverageMinusCoverageSq => {
                let coverage = linear_f32_from_linear_u8(input_color.a());
                let alpha = 2.0 * coverage - coverage * coverage;
                Color32::from_white_alpha(ecolor::linear_u8_from_linear_f32(alpha))
            }
        }
    }

    /// Convert coverage to alpha.
    #[inline(always)]
    pub fn alpha_from_coverage(self, coverage: f32) -> f32 {
        let coverage = coverage.clamp(0.0, 1.0);
        match self {
            Self::Off | Self::Gamma(1.0) => coverage,
            Self::Gamma(gamma) => coverage.powf(gamma),
            Self::TwoCoverageMinusCoverageSq => 2.0 * coverage - coverage * coverage,
        }
    }

    #[inline(always)]
    pub fn color_from_coverage(self, coverage: f32) -> Color32 {
        let alpha = self.alpha_from_coverage(coverage);
        Color32::from_white_alpha(ecolor::linear_u8_from_linear_f32(alpha))
    }

    /// Convert this into the closest gamma exponent
    pub fn to_gamma(self) -> f32 {
        match self {
            Self::Off => 1.0,
            Self::Gamma(gamma) => gamma,
            Self::TwoCoverageMinusCoverageSq => 0.5, // approximately the same
        }
    }
}

// ----------------------------------------------------------------------------

/// A change to an image.
///
/// Either a whole new image, or an update to a rectangular region of it.
#[derive(Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[must_use = "The painter must take care of this"]
pub struct ImageDelta {
    /// What to set the texture to.
    ///
    /// If [`Self::pos`] is `None`, this describes the whole texture.
    ///
    /// If [`Self::pos`] is `Some`, this describes a patch of the whole image starting at [`Self::pos`].
    pub image: ImageData,

    pub options: TextureOptions,

    /// If `None`, set the whole texture to [`Self::image`].
    ///
    /// If `Some(pos)`, update a sub-region of an already allocated texture with the patch in [`Self::image`].
    pub pos: Option<[usize; 2]>,
}

impl ImageDelta {
    /// Update the whole texture.
    pub fn full(image: impl Into<ImageData>, options: TextureOptions) -> Self {
        Self {
            image: image.into(),
            options,
            pos: None,
        }
    }

    /// Update a sub-region of an existing texture.
    pub fn partial(pos: [usize; 2], image: impl Into<ImageData>, options: TextureOptions) -> Self {
        Self {
            image: image.into(),
            options,
            pos: Some(pos),
        }
    }

    /// Is this affecting the whole texture?
    /// If `false`, this is a partial (sub-region) update.
    pub fn is_whole(&self) -> bool {
        self.pos.is_none()
    }
}

// ----------------------------------------------------------------------------
// SIMD RGBA premultiplication matching `Color32::from_rgba_unmultiplied` bit-for-bit.
//
// Each channel computes `p = val * alpha + 128; ((p + (p >> 8)) >> 8) as u8`,
// which equals the exact rounded division `(2 * val * alpha + 255) / 510` for all
// `val, alpha in 0..=255`. Setting the alpha lane's multiplicand to `255` via OR
// preserves the alpha byte unchanged because `mul_frac_round(255, a) == a` for all `a`.

#[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
fn premultiply_rgba_slice(rgba: &[u8], out: &mut [Color32]) {
    #[cfg(target_feature = "avx2")]
    {
        // SAFETY: Compiled with `target_feature = "avx2"`.
        #[expect(unsafe_code)]
        unsafe {
            premul_slice_avx2(rgba, out);
        }
    }

    #[cfg(not(target_feature = "avx2"))]
    {
        if std::arch::is_x86_feature_detected!("avx2") {
            // SAFETY: We checked that the CPU supports AVX2 via `is_x86_feature_detected!`.
            #[expect(unsafe_code)]
            unsafe {
                premul_slice_avx2(rgba, out);
            }
        } else {
            // SAFETY: Compiled with `target_feature = "sse2"`.
            #[expect(unsafe_code)]
            unsafe {
                premul_slice_sse2(rgba, out);
            }
        }
    }
}

#[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
#[target_feature(enable = "avx2")]
fn premul_slice_avx2(rgba: &[u8], out: &mut [Color32]) {
    use core::arch::x86_64::{
        _mm_cvtsi128_si64, _mm_set_epi64x, _mm_srli_si128, _mm256_add_epi16,
        _mm256_castsi256_si128, _mm256_cvtepu8_epi16, _mm256_extracti128_si256, _mm256_mullo_epi16,
        _mm256_or_si256, _mm256_packus_epi16, _mm256_permute4x64_epi64, _mm256_set_epi16,
        _mm256_set1_epi16, _mm256_shufflehi_epi16, _mm256_shufflelo_epi16, _mm256_srli_epi16,
    };

    let alpha_255 = _mm256_set_epi16(255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0);
    let round128 = _mm256_set1_epi16(128);

    let (blocks, rem) = rgba.as_chunks::<32>();
    let (out_blocks, out_rem) = out.as_chunks_mut::<8>();
    for (src, dst) in core::iter::zip(blocks, out_blocks) {
        let q0 = i64::from_ne_bytes([
            src[0], src[1], src[2], src[3], src[4], src[5], src[6], src[7],
        ]);
        let q1 = i64::from_ne_bytes([
            src[8], src[9], src[10], src[11], src[12], src[13], src[14], src[15],
        ]);
        let q2 = i64::from_ne_bytes([
            src[16], src[17], src[18], src[19], src[20], src[21], src[22], src[23],
        ]);
        let q3 = i64::from_ne_bytes([
            src[24], src[25], src[26], src[27], src[28], src[29], src[30], src[31],
        ]);

        // Zero-extend pixels 0..4 into `lo` and pixels 4..8 into `hi`.
        let lo = _mm256_cvtepu8_epi16(_mm_set_epi64x(q1, q0));
        let hi = _mm256_cvtepu8_epi16(_mm_set_epi64x(q3, q2));

        // Broadcast each pixel's alpha lane (lane 3) across its R, G, B, A lanes.
        let a_lo = _mm256_shufflehi_epi16::<0xFF>(_mm256_shufflelo_epi16::<0xFF>(lo));
        let a_hi = _mm256_shufflehi_epi16::<0xFF>(_mm256_shufflelo_epi16::<0xFF>(hi));

        // Force alpha lane multiplicand to 255 so `mul_frac_round(255, a) == a`.
        let c_lo = _mm256_or_si256(lo, alpha_255);
        let c_hi = _mm256_or_si256(hi, alpha_255);

        let m_lo = _mm256_add_epi16(_mm256_mullo_epi16(c_lo, a_lo), round128);
        let m_hi = _mm256_add_epi16(_mm256_mullo_epi16(c_hi, a_hi), round128);

        let r_lo = _mm256_srli_epi16::<8>(_mm256_add_epi16(m_lo, _mm256_srli_epi16::<8>(m_lo)));
        let r_hi = _mm256_srli_epi16::<8>(_mm256_add_epi16(m_hi, _mm256_srli_epi16::<8>(m_hi)));

        // `packus` packs in-lane as [px0..2, px4..6 | px2..4, px6..8]; `0xD8` restores 0..8 order.
        let packed = _mm256_permute4x64_epi64::<0xD8>(_mm256_packus_epi16(r_lo, r_hi));

        let lo128 = _mm256_castsi256_si128(packed);
        let hi128 = _mm256_extracti128_si256::<1>(packed);
        let o0 = _mm_cvtsi128_si64(lo128).to_ne_bytes();
        let o1 = _mm_cvtsi128_si64(_mm_srli_si128::<8>(lo128)).to_ne_bytes();
        let o2 = _mm_cvtsi128_si64(hi128).to_ne_bytes();
        let o3 = _mm_cvtsi128_si64(_mm_srli_si128::<8>(hi128)).to_ne_bytes();
        *dst = [
            Color32::from_rgba_premultiplied(o0[0], o0[1], o0[2], o0[3]),
            Color32::from_rgba_premultiplied(o0[4], o0[5], o0[6], o0[7]),
            Color32::from_rgba_premultiplied(o1[0], o1[1], o1[2], o1[3]),
            Color32::from_rgba_premultiplied(o1[4], o1[5], o1[6], o1[7]),
            Color32::from_rgba_premultiplied(o2[0], o2[1], o2[2], o2[3]),
            Color32::from_rgba_premultiplied(o2[4], o2[5], o2[6], o2[7]),
            Color32::from_rgba_premultiplied(o3[0], o3[1], o3[2], o3[3]),
            Color32::from_rgba_premultiplied(o3[4], o3[5], o3[6], o3[7]),
        ];
    }

    premul_slice_sse2(rem, out_rem);
}

#[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
#[target_feature(enable = "sse2")]
fn premul_slice_sse2(rgba: &[u8], out: &mut [Color32]) {
    use core::arch::x86_64::{
        _mm_add_epi16, _mm_cvtsi128_si64, _mm_mullo_epi16, _mm_or_si128, _mm_packus_epi16,
        _mm_set_epi16, _mm_set_epi64x, _mm_set1_epi16, _mm_setzero_si128, _mm_shufflehi_epi16,
        _mm_shufflelo_epi16, _mm_srli_epi16, _mm_srli_si128, _mm_unpackhi_epi8, _mm_unpacklo_epi8,
    };

    let zero = _mm_setzero_si128();
    let alpha_255 = _mm_set_epi16(255, 0, 0, 0, 255, 0, 0, 0);
    let round128 = _mm_set1_epi16(128);

    let (blocks, rem) = rgba.as_chunks::<16>();
    let (out_blocks, out_rem) = out.as_chunks_mut::<4>();
    for (src, dst) in core::iter::zip(blocks, out_blocks) {
        let bits = u128::from_ne_bytes(*src);
        let v = _mm_set_epi64x((bits >> 64) as i64, bits as i64);

        let p01 = _mm_unpacklo_epi8(v, zero);
        let p23 = _mm_unpackhi_epi8(v, zero);

        let a01 = _mm_shufflehi_epi16::<0xFF>(_mm_shufflelo_epi16::<0xFF>(p01));
        let a23 = _mm_shufflehi_epi16::<0xFF>(_mm_shufflelo_epi16::<0xFF>(p23));

        let c01 = _mm_or_si128(p01, alpha_255);
        let c23 = _mm_or_si128(p23, alpha_255);

        let m01 = _mm_add_epi16(_mm_mullo_epi16(c01, a01), round128);
        let m23 = _mm_add_epi16(_mm_mullo_epi16(c23, a23), round128);

        let r01 = _mm_srli_epi16::<8>(_mm_add_epi16(m01, _mm_srli_epi16::<8>(m01)));
        let r23 = _mm_srli_epi16::<8>(_mm_add_epi16(m23, _mm_srli_epi16::<8>(m23)));

        let packed = _mm_packus_epi16(r01, r23);

        let o0 = _mm_cvtsi128_si64(packed).to_ne_bytes();
        let o1 = _mm_cvtsi128_si64(_mm_srli_si128::<8>(packed)).to_ne_bytes();
        *dst = [
            Color32::from_rgba_premultiplied(o0[0], o0[1], o0[2], o0[3]),
            Color32::from_rgba_premultiplied(o0[4], o0[5], o0[6], o0[7]),
            Color32::from_rgba_premultiplied(o1[0], o1[1], o1[2], o1[3]),
            Color32::from_rgba_premultiplied(o1[4], o1[5], o1[6], o1[7]),
        ];
    }

    let (tail, _) = rem.as_chunks::<4>();
    for (&[r, g, b, a], dst) in core::iter::zip(tail, out_rem) {
        *dst = Color32::from_rgba_unmultiplied(r, g, b, a);
    }
}

#[cfg(all(
    target_arch = "aarch64",
    target_feature = "neon",
    target_endian = "little"
))]
fn premultiply_rgba_slice(rgba: &[u8], out: &mut [Color32]) {
    // SAFETY: Compiled with `target_feature = "neon"`.
    #[expect(unsafe_code)]
    unsafe {
        premul_slice_neon(rgba, out);
    }
}

#[cfg(all(
    target_arch = "aarch64",
    target_feature = "neon",
    target_endian = "little"
))]
#[target_feature(enable = "neon")]
fn premul_slice_neon(rgba: &[u8], out: &mut [Color32]) {
    use core::arch::aarch64::{
        vaddq_u16, vcombine_u8, vcreate_u8, vdupq_n_u16, vdupq_n_u64, vget_high_u8, vget_lane_u64,
        vget_low_u8, vmlaq_u16, vmovl_u8, vorrq_u16, vqtbl1q_u8, vreinterpret_u64_u8,
        vreinterpretq_u16_u64, vshrn_n_u16, vshrq_n_u16,
    };

    let round128 = vdupq_n_u16(128);
    // [0, 0, 0, 255, 0, 0, 0, 255] in u16x8 (little-endian).
    let alpha_255 = vreinterpretq_u16_u64(vdupq_n_u64(0x00FF_0000_0000_0000));
    let a_idx = vcombine_u8(
        vcreate_u8(u64::from_ne_bytes([3, 3, 3, 3, 7, 7, 7, 7])),
        vcreate_u8(u64::from_ne_bytes([11, 11, 11, 11, 15, 15, 15, 15])),
    );

    let (blocks, rem) = rgba.as_chunks::<16>();
    let (out_blocks, out_rem) = out.as_chunks_mut::<4>();
    for (src, dst) in core::iter::zip(blocks, out_blocks) {
        let bits = u128::from_ne_bytes(*src);
        let lo8 = vcreate_u8(bits as u64);
        let hi8 = vcreate_u8((bits >> 64) as u64);
        let v = vcombine_u8(lo8, hi8);
        let a_bytes = vqtbl1q_u8(v, a_idx);

        let p01 = vorrq_u16(vmovl_u8(lo8), alpha_255);
        let p23 = vorrq_u16(vmovl_u8(hi8), alpha_255);
        let a01 = vmovl_u8(vget_low_u8(a_bytes));
        let a23 = vmovl_u8(vget_high_u8(a_bytes));

        let m01 = vmlaq_u16(round128, p01, a01);
        let m23 = vmlaq_u16(round128, p23, a23);

        let r01 = vshrn_n_u16::<8>(vaddq_u16(m01, vshrq_n_u16::<8>(m01)));
        let r23 = vshrn_n_u16::<8>(vaddq_u16(m23, vshrq_n_u16::<8>(m23)));

        let o0 = vget_lane_u64::<0>(vreinterpret_u64_u8(r01)).to_ne_bytes();
        let o1 = vget_lane_u64::<0>(vreinterpret_u64_u8(r23)).to_ne_bytes();
        *dst = [
            Color32::from_rgba_premultiplied(o0[0], o0[1], o0[2], o0[3]),
            Color32::from_rgba_premultiplied(o0[4], o0[5], o0[6], o0[7]),
            Color32::from_rgba_premultiplied(o1[0], o1[1], o1[2], o1[3]),
            Color32::from_rgba_premultiplied(o1[4], o1[5], o1[6], o1[7]),
        ];
    }

    let (tail, _) = rem.as_chunks::<4>();
    for (&[r, g, b, a], dst) in core::iter::zip(tail, out_rem) {
        *dst = Color32::from_rgba_unmultiplied(r, g, b, a);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_rgba_unmultiplied_exhaustive_pairs() {
        // Test all 65,536 (channel, alpha) pairs across R, G, and B simultaneously.
        let mut rgba = Vec::with_capacity(256 * 256 * 4);
        for a in 0..=255u8 {
            for v in 0..=255u8 {
                rgba.extend_from_slice(&[v, v.wrapping_add(85), v.wrapping_add(170), a]);
            }
        }

        let img = ColorImage::from_rgba_unmultiplied([256, 256], &rgba);
        for (i, (src, &got)) in core::iter::zip(rgba.chunks_exact(4), img.pixels()).enumerate() {
            let [r, g, b, a] = [src[0], src[1], src[2], src[3]];
            let expected = Color32::from_rgba_unmultiplied(r, g, b, a);
            assert_eq!(got, expected, "mismatch at pixel {i} ({r}, {g}, {b}, {a})");

            // Also verify against exact rounded integer division `(2*v*a + 255) / 510`.
            let exact = |v: u8| ((2 * u32::from(v) * u32::from(a) + 255) / 510) as u8;
            assert_eq!(
                got,
                Color32::from_rgba_premultiplied(exact(r), exact(g), exact(b), a),
                "exact rounding mismatch at pixel {i} ({r}, {g}, {b}, {a})"
            );
        }
    }

    #[test]
    fn from_rgba_unmultiplied_all_tail_lengths() {
        // Cover every remainder modulo 8 and 4 up to 33 pixels (empty, 1..7, 8, 9..33).
        let mut full = Vec::with_capacity(33 * 4);
        for i in 0..33u8 {
            let a = match i % 5 {
                0 => 0,
                1 => 255,
                2 => 1,
                3 => 128,
                _ => 254,
            };
            full.extend_from_slice(&[
                i.wrapping_mul(37),
                i.wrapping_mul(73),
                i.wrapping_mul(113),
                a,
            ]);
        }

        for len in 0..=33 {
            let slice = &full[..len * 4];
            let img = ColorImage::from_rgba_unmultiplied([len, 1], slice);
            let expected: Vec<Color32> = slice
                .chunks_exact(4)
                .map(|p| Color32::from_rgba_unmultiplied(p[0], p[1], p[2], p[3]))
                .collect();
            assert_eq!(
                img.pixels(),
                expected.as_slice(),
                "tail mismatch for length {len}"
            );
        }
    }

    #[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
    #[test]
    fn premul_slice_sse2_matches_scalar_all_pairs_and_tails() {
        // Directly exercise the SSE2 baseline even on AVX2-capable hosts.
        let mut rgba = Vec::with_capacity(256 * 256 * 4);
        for a in 0..=255u8 {
            for v in 0..=255u8 {
                rgba.extend_from_slice(&[v, v.wrapping_add(85), v.wrapping_add(170), a]);
            }
        }

        let mut out = vec![Color32::TRANSPARENT; 256 * 256];
        // SAFETY: Compiled with `target_feature = "sse2"`.
        #[expect(unsafe_code)]
        unsafe {
            premul_slice_sse2(&rgba, &mut out);
        }
        for (i, (src, &got)) in core::iter::zip(rgba.chunks_exact(4), &out).enumerate() {
            let expected = Color32::from_rgba_unmultiplied(src[0], src[1], src[2], src[3]);
            assert_eq!(got, expected, "SSE2 mismatch at pixel {i}");
        }

        for len in 0..=17 {
            let mut sub_out = vec![Color32::TRANSPARENT; len];
            // SAFETY: Compiled with `target_feature = "sse2"`.
            #[expect(unsafe_code)]
            unsafe {
                premul_slice_sse2(&rgba[..len * 4], &mut sub_out);
            }
            assert_eq!(
                sub_out.as_slice(),
                &out[..len],
                "SSE2 tail mismatch for length {len}"
            );
        }
    }
}
