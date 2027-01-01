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
    Waiting(&'static str),
    DirectQuick,
    Quick { row: usize, needs_switch: bool },
    Region,
    Sensitive,
    Updating,
    Ready,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub(super) struct Matches {
    pub inside: bool,
    pub qq: bool,
    pub switch: bool,
    pub quick: bool,
    pub confirm: bool,
    pub normal_confirm: bool,
    pub region: bool,
    #[serde(rename = "account_selected", serialize_with = "selected_as_bool")]
    pub selected_row: Option<usize>,
    pub target_region: bool,
}

fn selected_as_bool<S: serde::Serializer>(
    row: &Option<usize>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_bool(row.is_some())
}

mod selection;
use selection::{selected_row, RegionLabel};

pub(super) struct LoginScreen {
    label: RegionLabel,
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
        let label = RegionLabel::load(&path.with_file_name("ZZGFBHV1.otf"))?;
        Ok(Self {
            sprites,
            frame,
            label,
        })
    }

    pub(super) fn inspect(
        &mut self,
        window: HWND,
        step: &ClickStep,
    ) -> Result<(LoginView, Option<Matches>), String> {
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
            Ok(check_button(
                &self.sprites,
                self.frame.as_mut_slice(),
                step,
                &self.label,
            ))
        }
    }
}

fn check_button(
    sprites: &[u8],
    frame: &[u32],
    step: &ClickStep,
    label: &RegionLabel,
) -> (LoginView, Option<Matches>) {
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
        return (LoginView::Updating, None);
    }

    // 只看验证弹窗和扫码页的边框、关闭按钮，不识别输入内容或二维码。
    let dialog_button = |x| {
        [140, 300].iter().any(|&sx| {
            [455, 495, 535]
                .iter()
                .any(|&sy| matches(x, 503, sx, sy, 142, 37, 120))
        })
    };
    // 关闭按钮的深色底与纯暗背景很接近，必须同时匹配亮色轮廓。
    if [300, 335, 370]
        .iter()
        .any(|&sx| matches(924, 196, sx, 405, 30, 30, 0) && matches(924, 196, sx, 405, 30, 30, 100))
        || [583, 588].iter().any(|&y| {
            [90, 150, 210]
                .iter()
                .any(|&sx| matches(1127, y, sx, 400, 48, 13, 120))
        })
        || (dialog_button(495) && dialog_button(643))
    {
        return (LoginView::Sensitive, None);
    }

    let px = step.x as usize * WIDTH / step.width as usize;
    let py = step.y as usize * HEIGHT / step.height as usize;
    let inside = |x, y, w, h| (x..x + w).contains(&px) && (y..y + h).contains(&py);
    let qq = || {
        [770, 825]
            .iter()
            .any(|&sy| matches(1097, 296, 285, sy, 100, 52, 120))
    };
    let switch = || {
        [190, 212]
            .iter()
            .any(|&sy| matches(1094, 605, 0, sy, 117, 21, 120))
    };
    // 仅返回普通登录的标识允许布局偏移 ±4px。确认按钮位置和颜色阈值保持不变。
    let quick_page = || {
        [1094, 1091, 1097].iter().any(|&x| {
            [598, 595, 601].iter().any(|&y| {
                [190, 212]
                    .iter()
                    .any(|&sy| matches(x, y, 120, sy, 117, 21, 120))
            })
        })
    };
    // 两页共用确认键图案。快捷页 y=38+496，普通页 y=50+495。
    let confirm = |y| {
        [80, 135]
            .iter()
            .any(|&sy| matches(1046, y, 0, sy, 207, 52, 120))
    };
    let region = || {
        [255, 321]
            .iter()
            .any(|&sy| matches(743, 601, 0, sy, 337, 66, 120))
    };
    let confirm_quick = confirm(534);
    let region = region();
    let matched = Matches {
        inside: match step.label.as_str() {
            "QQ 登录" => inside(1042, 296, 211, 52),
            "切换至快速登录" => inside(1094, 605, 117, 21),
            "确定快捷登录" => inside(1046, 534, 207, 52),
            "确认选择大区（艾欧尼亚）" => inside(743, 601, 337, 66),
            _ => false,
        },
        qq: qq(),
        switch: switch(),
        quick: quick_page(),
        confirm: confirm_quick,
        normal_confirm: confirm(545),
        region,
        selected_row: if confirm_quick && step.label == "确定快捷登录" {
            selected_row(frame)
        } else {
            None
        },
        target_region: region && step.label == "确认选择大区（艾欧尼亚）" && label.matches(frame),
    };
    (classify(&step.label, matched), Some(matched))
}

fn classify(label: &str, m: Matches) -> LoginView {
    use LoginView::*;
    let quick_only = m.confirm && m.quick && !m.normal_confirm && !m.switch && !m.qq && !m.region;
    // 直接进入快捷页时只更换待核验的步骤，绝不投递当前步骤的坐标。
    if matches!(label, "QQ 登录" | "切换至快速登录") && quick_only {
        return DirectQuick;
    }
    if !m.inside {
        return Waiting("坐标不在预期按钮内，请取消并检查坐标");
    }
    if (m.normal_confirm && (m.confirm || m.quick || m.qq || m.region))
        || (m.qq && (m.switch || m.quick || m.confirm || m.region))
        || (m.region && (m.switch || m.quick || m.confirm))
        || (m.switch && (m.quick || m.confirm))
    {
        return Waiting("页面切换中，多个页面标识同时可见");
    }
    match label {
        "QQ 登录" if m.qq => Ready,
        "QQ 登录" => Waiting("等待登录器自检结束和 QQ 登录按钮就绪"),
        "切换至快速登录" if m.switch => Ready,
        "切换至快速登录" => Waiting("等待切换按钮或完整的快捷登录页"),
        "确定快捷登录" if m.switch || m.normal_confirm => {
            Waiting("切换已发送，仍在普通登录页，不会重复点击")
        }
        "确定快捷登录" if !m.quick && !m.confirm => {
            Waiting("等待快捷登录确认键和返回普通登录标识")
        }
        "确定快捷登录" if m.confirm => match m.selected_row {
            Some(row) => Quick {
                row,
                needs_switch: !m.quick,
            },
            None => Waiting("未确认唯一选中账号，请在官方登录器中选择或手动登录"),
        },
        "确定快捷登录" => Waiting("未识别到快捷登录确认键"),
        "确认选择大区（艾欧尼亚）" if m.region && m.target_region => Region,
        "确认选择大区（艾欧尼亚）" if m.region => {
            Waiting("未确认已选艾欧尼亚，请在官方登录器中选择或手动进入")
        }
        _ => Waiting("等待大区选择页，若需验证请手动处理"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_button(
        sprites: &[u8],
        frame: &[u32],
        step: &ClickStep,
    ) -> (LoginView, Option<Matches>) {
        super::check_button(sprites, frame, step, &RegionLabel::test_label())
    }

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
        };
        for (x, y) in [
            (285, 770),
            (350, 0),
            (90, 400),
            (0, 190),
            (0, 80),
            (120, 190),
            (0, 255),
        ] {
            for row in y..y + 10 {
                let start = (row * 600 + x) * 4;
                sprites[start..start + 40].fill(255);
            }
        }
        assert!(matches!(
            check_button(&sprites, &frame, &step).0,
            LoginView::Waiting(_)
        ));
        for row in 296..306 {
            frame[row * WIDTH + 1097..row * WIDTH + 1107].fill(0xffffff);
        }
        assert_eq!(check_button(&sprites, &frame, &step).0, LoginView::Ready);
        step.x = 100;
        assert!(matches!(
            check_button(&sprites, &frame, &step).0,
            LoginView::Waiting(_)
        ));
        step.x = 1721;
        for row in 583..593 {
            frame[row * WIDTH + 1127..row * WIDTH + 1137].fill(0xffffff);
        }
        assert_eq!(
            check_button(&sprites, &frame, &step).0,
            LoginView::Sensitive
        );
        frame[583 * WIDTH..593 * WIDTH].fill(0);
        step.label = "切换至快速登录".into();
        step.y = 923;
        for row in 605..615 {
            frame[row * WIDTH + 1094..row * WIDTH + 1104].fill(0xffffff);
        }
        assert!(matches!(
            check_button(&sprites, &frame, &step).0,
            LoginView::Waiting(_)
        ));
        frame[296 * WIDTH..306 * WIDTH].fill(0);
        assert_eq!(check_button(&sprites, &frame, &step).0, LoginView::Ready);
        step.label = "确定快捷登录".into();
        step.y = 842;
        frame[605 * WIDTH..615 * WIDTH].fill(0);
        for row in 534..544 {
            frame[row * WIDTH + 1046..row * WIDTH + 1056].fill(0xffffff);
        }
        assert!(matches!(
            check_button(&sprites, &frame, &step).0,
            LoginView::Waiting(_)
        ));
        selection::draw_selected(&mut frame, 312);
        assert_eq!(
            check_button(&sprites, &frame, &step).0,
            LoginView::Quick {
                row: 312,
                needs_switch: true
            }
        );
        for row in 545..555 {
            frame[row * WIDTH + 1046..row * WIDTH + 1056].fill(0xffffff);
        }
        assert!(matches!(
            check_button(&sprites, &frame, &step).0,
            LoginView::Waiting(_)
        ));
        frame[545 * WIDTH..555 * WIDTH].fill(0);
        for row in 598..608 {
            frame[row * WIDTH + 1094..row * WIDTH + 1104].fill(0xffffff);
        }
        assert_eq!(
            check_button(&sprites, &frame, &step).0,
            LoginView::Quick {
                row: 312,
                needs_switch: false
            }
        );
        for (dx, dy, expected) in [(3, 3, true), (-4, -4, true), (18, 18, false)] {
            frame[590 * WIDTH..630 * WIDTH].fill(0);
            for row in 598 + dy..608 + dy {
                let start = (row * WIDTH as i32 + 1094 + dx) as usize;
                frame[start..start + 10].fill(0xffffff);
            }
            let view = check_button(&sprites, &frame, &step).0;
            assert_eq!(
                matches!(
                    view,
                    LoginView::Quick {
                        needs_switch: false,
                        ..
                    }
                ),
                expected
            );
            step.label = "切换至快速登录".into();
            step.y = 923;
            assert_eq!(
                check_button(&sprites, &frame, &step).0 == LoginView::DirectQuick,
                expected
            );
            step.label = "确定快捷登录".into();
            step.y = 842;
        }
        frame[590 * WIDTH..630 * WIDTH].fill(0);
        step.label = "确认选择大区（艾欧尼亚）".into();
        step.x = 1371;
        step.y = 953;
        for row in 601..611 {
            frame[row * WIDTH + 743..row * WIDTH + 753].fill(0xffffff);
        }
        assert!(matches!(
            check_button(&sprites, &frame, &step).0,
            LoginView::Waiting(_)
        ));
        frame[534 * WIDTH..544 * WIDTH].fill(0);
        assert!(matches!(
            check_button(&sprites, &frame, &step).0,
            LoginView::Waiting(_)
        ));
        RegionLabel::test_label().draw(&mut frame);
        assert_eq!(check_button(&sprites, &frame, &step).0, LoginView::Region);
        for row in 21..31 {
            frame[row * WIDTH + 930..row * WIDTH + 940].fill(0xffffff);
        }
        assert_eq!(check_button(&sprites, &frame, &step).0, LoginView::Updating);
    }

    #[test]
    fn four_visible_pages_complete_without_controller_confirmation() {
        use super::super::flow::{Action, Flow, Sample, Target, Window, STEPS};
        use std::time::Duration;
        use windows::Win32::Foundation::LPARAM;

        // 22:49:46 的记录：普通登录页切换键消失，快捷确认键出现，返回标识缺失。
        let normal = Matches {
            inside: true,
            qq: false,
            switch: true,
            quick: false,
            confirm: false,
            normal_confirm: true,
            region: false,
            selected_row: None,
            target_region: false,
        };
        let quick = Matches {
            switch: false,
            confirm: true,
            normal_confirm: false,
            selected_row: Some(312),
            ..normal
        };
        let window = Window {
            hwnd: HWND(1 as _),
            pid: 1,
        };
        let target = |i| Target {
            window,
            child: HWND(2 as _),
            coords: LPARAM(i),
        };
        let sample =
            |index: usize, m| Sample::Page(target(index as isize), classify(STEPS[index], m));
        let now = Duration::ZERO;
        let mut f = Flow::default();
        for (index, m) in [
            (
                0,
                Matches {
                    qq: true,
                    switch: false,
                    normal_confirm: false,
                    ..normal
                },
            ),
            (1, normal),
        ] {
            assert_eq!(f.step, index);
            assert!(matches!(f.poll(sample(index, m), now), Action::Wait(_)));
            assert_eq!(
                f.poll(sample(index, m), now),
                Action::Send(target(index as isize))
            );
            f.sent(now);
        }
        let page = sample(2, quick);
        for obs in [sample(2, normal), page, Sample::Away, page] {
            assert!(matches!(f.poll(obs, now), Action::Wait(_)));
        }
        assert_eq!(f.poll(page, now), Action::Send(target(2)));
        f.sent(now);
        for _ in 0..3 {
            assert!(matches!(f.poll(sample(3, quick), now), Action::Wait(_)));
        }
        assert_eq!(f.step, 3);
        let region = Matches {
            region: true,
            switch: false,
            normal_confirm: false,
            ..normal
        };
        for _ in 0..3 {
            assert!(matches!(f.poll(sample(3, region), now), Action::Wait(_)));
        }
        let selected = sample(
            3,
            Matches {
                target_region: true,
                ..region
            },
        );
        assert!(matches!(f.poll(selected, now), Action::Wait(_)));
        assert_eq!(f.poll(selected, now), Action::Send(target(3)));
        f.sent(now);
        assert!(matches!(f.poll(selected, now), Action::Wait(_)));
        assert_eq!(f.poll(Sample::Client, now), Action::Complete);
    }

    #[test]
    fn transitions_missing_markers_and_wrong_coordinates_never_enable_clicks() {
        use LoginView::*;
        let quick = Matches {
            inside: true,
            qq: false,
            switch: false,
            quick: true,
            confirm: true,
            normal_confirm: false,
            region: false,
            selected_row: None,
            target_region: false,
        };
        for label in ["QQ 登录", "切换至快速登录"] {
            assert_eq!(classify(label, quick), DirectQuick);
            assert!(matches!(
                classify(
                    label,
                    Matches {
                        switch: true,
                        ..quick
                    }
                ),
                Waiting(_)
            ));
        }
        for m in [
            Matches {
                inside: false,
                ..quick
            },
            Matches {
                switch: true,
                ..quick
            },
            Matches {
                normal_confirm: true,
                ..quick
            },
            Matches {
                confirm: false,
                ..quick
            },
            Matches { qq: true, ..quick },
            Matches {
                region: true,
                ..quick
            },
        ] {
            assert!(matches!(classify("确定快捷登录", m), Waiting(_)));
        }
        let old = Matches {
            switch: true,
            quick: false,
            confirm: false,
            ..quick
        };
        assert!(matches!(classify("确定快捷登录",old),Waiting(s) if s.contains("仍在普通登录页")));
        assert!(
            matches!(classify("确定快捷登录",Matches{inside:false,..quick}),Waiting(s) if s.contains("坐标"))
        );
        let missing = Matches {
            quick: false,
            ..quick
        };
        assert!(matches!(classify("确定快捷登录", missing), Waiting(_)));
        let missing = Matches {
            selected_row: Some(312),
            ..missing
        };
        assert_eq!(
            classify("确定快捷登录", missing),
            Quick {
                row: 312,
                needs_switch: true
            }
        );
        for label in ["QQ 登录", "切换至快速登录"] {
            assert!(matches!(classify(label, missing), Waiting(_)));
        }
        for conflict in [
            Matches {
                qq: true,
                ..missing
            },
            Matches {
                normal_confirm: true,
                ..missing
            },
            Matches {
                switch: true,
                ..missing
            },
            Matches {
                region: true,
                ..missing
            },
            Matches {
                inside: false,
                ..missing
            },
            Matches {
                confirm: false,
                ..missing
            },
        ] {
            assert!(matches!(classify("确定快捷登录", conflict), Waiting(_)));
        }
    }
}
