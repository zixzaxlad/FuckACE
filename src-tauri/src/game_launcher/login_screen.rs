use super::ClickStep;
use crate::overlay::DibBuffer;
use image_webp::WebPDecoder;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::Graphics::Gdi::{
    ClientToScreen, GdiFlush, GetDC, ReleaseDC, SetBrushOrgEx, SetStretchBltMode, StretchBlt,
    HALFTONE, SRCCOPY,
};

// Launcher/data/client_ui/web/assets/index.css 使用 1280×768 布局，按钮取自同目录的 ui.webp。
const WIDTH: usize = 1280;
const HEIGHT: usize = 768;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum LoginView {
    Waiting,
    Updating,
    Ready,
}

pub(super) struct LoginScreen {
    sprites: Vec<u8>,
    frame: DibBuffer,
}

impl LoginScreen {
    pub(super) fn load(root: &Path) -> Result<Self, String> {
        let path = root.join("Launcher/data/client_ui/web/assets/ui.webp");
        let file =
            File::open(&path).map_err(|e| format!("无法读取登录器按钮 {}：{e}", path.display()))?;
        let mut decoder = WebPDecoder::new(BufReader::new(file)).map_err(|e| e.to_string())?;
        if decoder.dimensions() != (600, 1000) || !decoder.has_alpha() {
            return Err("登录器按钮资源已变化，无法确认登录界面".into());
        }
        let mut sprites = vec![0; 600 * 1000 * 4];
        decoder
            .read_image(&mut sprites)
            .map_err(|e| e.to_string())?;
        let frame = unsafe { DibBuffer::new(WIDTH, HEIGHT) }.ok_or("无法创建登录器画面缓冲区")?;
        Ok(Self { sprites, frame })
    }

    pub(super) fn inspect(&mut self, window: HWND, step: &ClickStep) -> Result<LoginView, String> {
        unsafe {
            let mut origin = POINT::default();
            ClientToScreen(window, &mut origin)
                .ok()
                .map_err(|e| e.to_string())?;
            let screen = GetDC(HWND::default());
            SetStretchBltMode(self.frame.dc, HALFTONE);
            let _ = SetBrushOrgEx(self.frame.dc, 0, 0, None);
            let copied = StretchBlt(
                self.frame.dc,
                0,
                0,
                WIDTH as i32,
                HEIGHT as i32,
                screen,
                origin.x,
                origin.y,
                step.width,
                step.height,
                SRCCOPY,
            );
            ReleaseDC(HWND::default(), screen);
            if !copied.as_bool() || !GdiFlush().as_bool() {
                return Err("无法读取登录器画面，已停止点击".into());
            }
            Ok(check_button(&self.sprites, self.frame.as_mut_slice(), step))
        }
    }
}

fn check_button(sprites: &[u8], frame: &[u32], step: &ClickStep) -> LoginView {
    // 按钮只比较亮色图案，更新图标还需匹配深色底，避免把金色背景误认成图标。
    let matches = |x: usize, y: usize, sx: usize, sy: usize, w: usize, h: usize, min_light: u8| {
        (y - 1..=y + 1).any(|top| {
            (x - 1..=x + 1).any(|left| {
                let mut error = 0;
                let mut samples = 0;
                for row in 0..h {
                    for col in 0..w {
                        let i = ((sy + row) * 600 + sx + col) * 4;
                        let [r, g, b, a] = sprites[i..i + 4].try_into().unwrap();
                        if a < 220 || r.max(g).max(b) < min_light {
                            continue;
                        }
                        let [blue, green, red, _] =
                            frame[(top + row) * WIDTH + left + col].to_le_bytes();
                        error += r.abs_diff(red) as u32
                            + g.abs_diff(green) as u32
                            + b.abs_diff(blue) as u32;
                        samples += 1;
                    }
                }
                samples > 40 && error < samples * 3 * 29
            })
        })
    };
    if [350, 390, 430]
        .iter()
        .any(|&sx| matches(930, 21, sx, 0, 33, 33, 0))
    {
        return LoginView::Updating;
    }

    let px = step.x as usize * WIDTH / step.width as usize;
    let py = step.y as usize * HEIGHT / step.height as usize;
    let inside = |x, y, w, h| (x..x + w).contains(&px) && (y..y + h).contains(&py);
    let ready = match step.label.as_str() {
        "QQ 登录" => {
            inside(1042, 296, 211, 52)
                && [770, 825]
                    .iter()
                    .any(|&sy| matches(1097, 296, 285, sy, 100, 52, 120))
        }
        "切换至快速登录" => {
            inside(1094, 605, 117, 21)
                && [190, 212]
                    .iter()
                    .any(|&sy| matches(1094, 605, 0, sy, 117, 21, 120))
        }
        "确定快捷登录" => {
            inside(1046, 534, 207, 52)
                && [80, 135]
                    .iter()
                    .any(|&sy| matches(1046, 534, 0, sy, 207, 52, 120))
        }
        "确认选择大区（艾欧尼亚）" => {
            inside(743, 601, 337, 66)
                && [255, 321]
                    .iter()
                    .any(|&sy| matches(743, 601, 0, sy, 337, 66, 120))
        }
        _ => false,
    };
    if ready {
        LoginView::Ready
    } else {
        LoginView::Waiting
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_clicks_the_expected_button_without_update_progress() {
        let mut sprites = vec![0; 600 * 1000 * 4];
        let mut frame = vec![0; WIDTH * HEIGHT];
        let mut step = ClickStep {
            label: "QQ 登录".into(),
            executable: "Launcher/Client.exe".into(),
            x: 1721,
            y: 482,
            width: 1920,
            height: 1152,
            delay_seconds: 8,
        };
        for (x, y) in [(285, 770), (350, 0)] {
            for row in y..y + 10 {
                let start = (row * 600 + x) * 4;
                sprites[start..start + 40].fill(255);
            }
        }
        assert_eq!(check_button(&sprites, &frame, &step), LoginView::Waiting);
        for row in 296..306 {
            frame[row * WIDTH + 1097..row * WIDTH + 1107].fill(0xffffff);
        }
        assert_eq!(check_button(&sprites, &frame, &step), LoginView::Ready);
        step.x = 100;
        assert_eq!(check_button(&sprites, &frame, &step), LoginView::Waiting);
        step.x = 1721;
        for row in 21..31 {
            frame[row * WIDTH + 930..row * WIDTH + 940].fill(0xffffff);
        }
        assert_eq!(check_button(&sprites, &frame, &step), LoginView::Updating);
    }
}
