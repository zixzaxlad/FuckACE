use super::WIDTH;
use std::path::Path;

// .quick-item input:checked 的青色边框及左侧标记。文字从 x+20 开始，不读取文本。
pub(super) fn selected_row(frame: &[u32]) -> Option<usize> {
    let mut found = None;
    // 只接受完整可见的一行。滚动后行的顶部不一定在 34px 的倍数位置。
    for top in 312..=385 {
        let pixel = |x: usize, y: usize| frame[(top + y) * WIDTH + 1048 + x].to_le_bytes();
        let edge = |x, y| {
            let [b, g, r, _] = pixel(x, y);
            r < 55 && g >= 68 && b >= 85 && b > r + 48 && g > r + 39
        };
        if (1..28).filter(|&y| edge(0, y) && edge(199, y)).count() < 23
            || (2..18).filter(|&x| edge(x, 0) && edge(x, 28)).count() < 13
        {
            continue;
        }
        let mut mark = 0;
        for y in 6..23 {
            for x in 3..17 {
                let [b, g, r, _] = pixel(x, y);
                if b > 165 && g > 165 && r > 100 && g > r {
                    mark += 1;
                }
            }
        }
        if !(25..=75).contains(&mark) {
            continue;
        }
        if found.is_some() {
            return None;
        }
        found = Some(top);
    }
    found
}

// 官方 .server-icon-name 居中于 x=907，40px 字号、2px 字距。
// 只比对这四个字的前景掩码，不识别或存储其他文本。
const ADVANCE: usize = 42;
const HEIGHT: usize = 50;
type Glyph = [u64; HEIGHT];
pub(super) struct RegionLabel([Glyph; 4]);

impl RegionLabel {
    pub(super) fn load(path: &Path) -> Result<Self, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("无法读取大区名称字体：{e}"))?;
        let font = fontdue::Font::from_bytes(
            bytes,
            fontdue::FontSettings {
                load_substitutions: false,
                ..Default::default()
            },
        )
        .map_err(|e| format!("无法解析大区名称字体：{e}"))?;
        let mut label = Self([[0; HEIGHT]; 4]);
        for (rows, ch) in label.0.iter_mut().zip("艾欧尼亚".chars()) {
            if !font.has_glyph(ch) {
                return Err("字体缺少目标大区文字，请手动登录".into());
            }
            let (metrics, alpha) = font.rasterize(ch, 40.0);
            let top = 39 - metrics.ymin - metrics.height as i32;
            for (i, a) in alpha.iter().enumerate() {
                let x = metrics.xmin + (i % metrics.width) as i32;
                let y = top + (i / metrics.width) as i32;
                if *a >= 128 && (0..ADVANCE as i32).contains(&x) && (0..HEIGHT as i32).contains(&y)
                {
                    rows[y as usize] |= 1 << x;
                }
            }
            if rows.iter().all(|row| *row == 0) {
                return Err("大区字形不可用，请手动登录".into());
            }
        }
        Ok(label)
    }

    pub(super) fn matches(&self, frame: &[u32]) -> bool {
        // 将四个字分别比较，不能用三个相同的字补偿另一个错误或缺失的字。
        let mut visible = [[0u64; HEIGHT + 20]; 4];
        for (i, rows) in visible.iter_mut().enumerate() {
            for (y, row) in rows.iter_mut().enumerate() {
                for x in 0..ADVANCE + 8 {
                    let [b, g, r, _] =
                        frame[(471 + y) * WIDTH + 819 + i * ADVANCE + x].to_le_bytes();
                    if r >= 150 && g >= 142 && b >= 125 && r.abs_diff(b) < 64 && g.abs_diff(r) < 32
                    {
                        *row |= 1 << x;
                    }
                }
            }
        }
        (0..=20).any(|dy| {
            (0..=8).any(|dx| {
                self.0.iter().zip(&visible).all(|(expected, actual)| {
                    let mut pixels = 0;
                    let mut different = 0;
                    for (a, b) in expected.iter().zip(&actual[dy..]) {
                        let b = (b >> dx) & ((1u64 << ADVANCE) - 1);
                        pixels += a.count_ones() + b.count_ones();
                        different += (a ^ b).count_ones();
                    }
                    different * 4 < pixels
                })
            })
        })
    }

    #[cfg(test)]
    pub(super) fn test_label() -> Self {
        let mut label = Self([[0; HEIGHT]; 4]);
        for (i, glyph) in label.0.iter_mut().enumerate() {
            glyph[8..36].fill(0x0000ffff << (i * 5));
        }
        label
    }
    #[cfg(test)]
    pub(super) fn draw(&self, frame: &mut [u32]) {
        for (i, glyph) in self.0.iter().enumerate() {
            for (y, row) in glyph.iter().enumerate() {
                for x in 0..ADVANCE {
                    if row & (1 << x) != 0 {
                        frame[(481 + y) * WIDTH + 823 + i * ADVANCE + x] = 0xf0e7d6;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
pub(super) fn draw_selected(frame: &mut [u32], top: usize) {
    for y in 0..29 {
        for x in 0..200 {
            let pixel = if x == 0 || x == 199 || y == 0 || y == 28 {
                0x0596a9
            } else if (6..11).contains(&x) && (9..19).contains(&y) {
                0xcafbf8
            } else {
                0x1e2329
            };
            frame[(top + y) * WIDTH + 1048 + x] = pixel;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn requires_one_visible_checked_row_without_using_its_text() {
        let mut frame = vec![0; WIDTH * 768];
        assert_eq!(selected_row(&frame), None);
        draw_selected(&mut frame, 346);
        assert_eq!(selected_row(&frame), Some(346));
        for y in 346..375 {
            frame[y * WIDTH + 1068..y * WIDTH + 1246].fill(0xffffff);
        }
        assert_eq!(selected_row(&frame), Some(346));
        draw_selected(&mut frame, 312);
        assert_eq!(selected_row(&frame), None);
        frame.fill(0);
        draw_selected(&mut frame, 390);
        assert_eq!(selected_row(&frame), None);
    }
    #[test]
    fn all_four_region_characters_must_match() {
        let label = RegionLabel::test_label();
        let mut frame = vec![0; WIDTH * 768];
        assert!(!label.matches(&frame));
        label.draw(&mut frame);
        assert!(label.matches(&frame));
        for y in 481..531 {
            frame[y * WIDTH + 949..y * WIDTH + 991].fill(0);
        }
        assert!(!label.matches(&frame));
    }
}
