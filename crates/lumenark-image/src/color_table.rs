//! Tables with a new color for every color, in the format `.cube` of Adobe and others.

use crate::color::{Rgb, decode, encode};

/// More would need a lot of memory for hardly any difference.
const HIGHEST_SIZE: u32 = 65;

/// From encoded sRGB to encoded sRGB. Light above white counts as white, except in
/// [`apply_bright`](Self::apply_bright).
#[derive(Debug, Clone, PartialEq)]
pub struct ColorTable {
    pub(crate) size: u32,
    /// The red of the color before changes first, then green, then blue.
    pub(crate) entries: Vec<[f32; 4]>,
    /// The values that the first and the last entry stand for.
    pub(crate) range: [Rgb; 2],
}

impl ColorTable {
    /// Read the content of a file. Also returns its title, if it has one.
    pub(crate) fn parse(content: &str) -> Result<(Self, Option<String>), String> {
        let mut size = 0;
        let mut title = None;
        let mut range = [[0.0; 3], [1.0; 3]];
        let mut entries = Vec::new();
        for line in content.trim_start_matches('\u{feff}').lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (keyword, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
            match keyword {
                "TITLE" => title = Some(rest.trim().trim_matches('"').trim().to_string()),
                "LUT_1D_SIZE" => return Err("it has only curves, and no table (3D LUT)".into()),
                "LUT_3D_SIZE" => {
                    size = rest.trim().parse().unwrap_or(0);
                    if !(2..=HIGHEST_SIZE).contains(&size) {
                        return Err(format!("its size is not from 2 to {HIGHEST_SIZE}"));
                    }
                }
                "DOMAIN_MIN" => range[0] = numbers(rest)?,
                "DOMAIN_MAX" => range[1] = numbers(rest)?,
                "LUT_3D_INPUT_RANGE" => {
                    let mut values = rest.split_whitespace().map(str::parse::<f32>);
                    let (Some(Ok(low)), Some(Ok(high))) = (values.next(), values.next()) else {
                        return Err(format!("this line is damaged: {line}"));
                    };
                    range = [[low; 3], [high; 3]];
                }
                // Something that other applications added.
                _ if keyword.starts_with(|c: char| c.is_ascii_alphabetic()) => {}
                _ => {
                    let [red, green, blue] = numbers(line)?.map(|value| value.clamp(0.0, 1.0));
                    entries.push([red, green, blue, 0.0]);
                }
            }
            if entries.len() > (size as usize).pow(3) {
                break;
            }
        }
        if size == 0 {
            return Err("it is not a color table".into());
        }
        if entries.len() != (size as usize).pow(3) {
            return Err("it does not have as many colors as it says".into());
        }
        // Also false for values that are no numbers.
        let is_range = (0..3).all(|i| range[1][i] > range[0][i]);
        if !is_range || !range.iter().flatten().all(|value| value.is_finite()) {
            return Err("its range of values is damaged".into());
        }
        let table = Self {
            size,
            entries,
            range,
        };
        Ok((table, title.filter(|title| !title.is_empty())))
    }

    /// Apply to linear light. Must match `apply_color_table` in `combine.wgsl`.
    ///
    /// Divides each cell into tetrahedra, which keeps greys neutral.
    pub(crate) fn apply(&self, light: Rgb) -> Rgb {
        let last = (self.size - 1) as f32;
        let [low, high] = self.range;
        let position: Rgb = std::array::from_fn(|i| {
            let value = encode(light[i].clamp(0.0, 1.0));
            ((value - low[i]) / (high[i] - low[i])).clamp(0.0, 1.0) * last
        });
        let cell = position.map(|value| (value as u32).min(self.size - 2));
        let part: Rgb = std::array::from_fn(|i| position[i] - cell[i] as f32);

        // From the first to the last corner, along the channel with the largest part first.
        let mut order = [0, 1, 2];
        order.sort_by(|a, b| part[*b].total_cmp(&part[*a]));
        let mut corner = cell;
        let mut result = self.entry(corner);
        let mut before = result;
        for channel in order {
            corner[channel] += 1;
            let color = self.entry(corner);
            for i in 0..3 {
                result[i] += (color[i] - before[i]) * part[channel];
            }
            before = color;
        }
        result.map(decode)
    }

    /// Like [`apply`](Self::apply), but light above white is replaced like the same color that is
    /// as bright as white, and stays brighter than it by the same factor.
    pub(crate) fn apply_bright(&self, light: Rgb) -> Rgb {
        let highest = light[0].max(light[1]).max(light[2]).max(1.0);
        self.apply(light.map(|value| value / highest))
            .map(|value| value * highest)
    }

    fn entry(&self, [red, green, blue]: [u32; 3]) -> Rgb {
        let [r, g, b, _] = self.entries[(red + self.size * (green + self.size * blue)) as usize];
        [r, g, b]
    }
}

fn numbers(text: &str) -> Result<Rgb, String> {
    let mut values = text.split_whitespace().map(|word| {
        let value = word.parse::<f32>().ok();
        value.filter(|value| value.is_finite())
    });
    match [values.next(), values.next(), values.next(), values.next()] {
        [Some(Some(a)), Some(Some(b)), Some(Some(c)), None] => Ok([a, b, c]),
        _ => Err(format!("this line is damaged: {text}")),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// The content of a file that changes encoded colors.
    pub(crate) fn cube(size: u32, change: impl Fn(Rgb) -> Rgb) -> String {
        let mut content = format!("TITLE \"Test\"\n# Comment\nLUT_3D_SIZE {size}\n\n");
        for index in 0..size.pow(3) {
            let steps = [index % size, index / size % size, index / size / size];
            let [r, g, b] = change(steps.map(|step| step as f32 / (size - 1) as f32));
            content += &format!("{r} {g} {b}\n");
        }
        content
    }

    fn assert_close(actual: Rgb, expected: Rgb) {
        let is_close = (0..3).all(|i| (actual[i] - expected[i]).abs() < 2e-3);
        assert!(is_close, "{actual:?} instead of {expected:?}");
    }

    #[test]
    fn test_colors() {
        let (same, title) = ColorTable::parse(&cube(5, |color| color)).unwrap();
        assert_eq!(title.as_deref(), Some("Test"));
        for color in [[0.1, 0.5, 0.9], [0.0; 3], [1.0; 3], [0.02, 0.7, 0.01]] {
            assert_close(same.apply(color), color);
        }
        assert_close(same.apply([5.0, -1.0, 0.5]), [1.0, 0.0, 0.5]);

        let (swapped, _) = ColorTable::parse(&cube(2, |[r, g, b]| [b, r, g])).unwrap();
        assert_close(swapped.apply([0.1, 0.5, 0.9]), [0.9, 0.1, 0.5]);
    }

    #[test]
    fn test_range() {
        let content = cube(3, |color| color);
        let content = format!("DOMAIN_MAX 2 2 2\r\n{content}");
        let (table, _) = ColorTable::parse(&content).unwrap();
        assert_close(table.apply([1.0; 3]), [decode(0.5); 3]);
        let content = content.replace("DOMAIN_MAX 2 2 2", "LUT_3D_INPUT_RANGE 0.0 2.0");
        assert_eq!(ColorTable::parse(&content).unwrap().0, table);
    }

    #[test]
    fn test_damaged_files() {
        let good = cube(2, |color| color);
        for bad in [
            String::new(),
            "LUT_3D_SIZE 1\n0 0 0".to_string(),
            "LUT_3D_SIZE 4000000000\n0 0 0".to_string(),
            "LUT_1D_SIZE 2\n0 0 0\n1 1 1".to_string(),
            format!("{good}0 0 0\n"),
            good.replace("0 0 0\n", ""),
            good.replace("0 0 0\n", "0 0 nan\n"),
            good.replace("0 0 0\n", "0 0\n"),
            format!("DOMAIN_MIN 1 1 1\n{good}"),
        ] {
            assert!(ColorTable::parse(&bad).is_err(), "{bad}");
        }
    }
}
