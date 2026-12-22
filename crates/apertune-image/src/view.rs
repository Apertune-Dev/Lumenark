//! Which part of a photo to render, and how large.

/// The part of a photo to render, and the size to render it at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    /// Top left corner in photo pixels.
    pub origin: [f32; 2],
    /// Width and height in photo pixels.
    pub size: [f32; 2],
    /// Width and height of the result in pixels.
    pub output: [u32; 2],
    /// Read single pixels of the full-size photo when reducing, instead of
    /// averages. Looks rough, but keeps the extremes.
    pub full_detail: bool,
}

impl View {
    /// The whole photo at full resolution.
    pub fn full([width, height]: [u32; 2]) -> Self {
        Self {
            origin: [0.0, 0.0],
            size: [width as f32, height as f32],
            output: [width, height],
            full_detail: false,
        }
    }

    /// Photo pixels per output pixel, for each axis.
    pub(crate) fn pixel_step(&self) -> [f32; 2] {
        [0, 1].map(|axis| self.size[axis] / self.output[axis].max(1) as f32)
    }

    /// The smallest mipmap level that still has a pixel for every output pixel.
    pub(crate) fn mip_level(&self, level_count: u32) -> u32 {
        if self.full_detail {
            return 0;
        }
        let [x, y] = self.pixel_step();
        let level = x.min(y).max(1.0).log2().floor() as u32;
        level.min(level_count.saturating_sub(1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mip_level() {
        let level = |scale: f32| {
            let view = View {
                origin: [0.0, 0.0],
                size: [scale * 10.0, scale * 10.0],
                output: [10, 10],
                full_detail: false,
            };
            view.mip_level(7)
        };
        assert_eq!(level(0.5), 0);
        assert_eq!(level(1.9), 0);
        assert_eq!(level(4.0), 2);
        assert_eq!(level(1000.0), 6);
    }
}
