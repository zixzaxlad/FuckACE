use super::{LoginView, HWND, LPARAM};
use std::time::Duration;

pub(super) const STEPS: [&str; 4] = [
    "QQ 登录",
    "切换至快速登录",
    "确定快捷登录",
    "确认选择大区（艾欧尼亚）",
];
pub(super) const TIMEOUT: Duration = Duration::from_secs(120);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Window {
    pub hwnd: HWND,
    pub pid: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Target {
    pub window: Window,
    pub child: HWND,
    pub coords: LPARAM,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Sample {
    Waiting,
    Updating,
    Unfocused,
    Away,
    Controller,
    Disabled,
    Redrawing,
    Hidden,
    Occluded,
    MappingFailed,
    Page(Target, LoginView),
    Client,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Action {
    Wait(&'static str),
    Pause(&'static str),
    Send(Target),
    Manual(&'static str),
    Complete,
}

#[derive(Default)]
pub(super) struct Flow {
    pub step: usize,
    window: Option<Window>,
    previous: Option<(Target, LoginView)>,
    switch_sent: bool,
    started: Duration,
}

impl Flow {
    pub fn expired(&self, now: Duration) -> bool {
        now - self.started >= TIMEOUT
    }

    pub fn pause(&mut self, reason: &'static str) -> Action {
        self.previous = None;
        Action::Pause(reason)
    }

    pub fn poll(&mut self, sample: Sample, now: Duration) -> Action {
        use Action::*;
        use Sample::*;

        if self.expired(now) {
            return Manual("等待超时，请在登录器中手动完成");
        }

        let previous = self.previous.take();
        match sample {
            Client => Complete,
            _ if self.step == STEPS.len() => Wait("已发送大区确认，等待客户端启动，不会重复点击"),
            Updating | Page(_, LoginView::Updating) if self.step == 0 => {
                self.window = None;
                Wait("正在更新，等待登录页重新就绪")
            }
            Updating | Page(_, LoginView::Updating) => {
                Manual("引导中出现更新，已停止操作，请更新后手动继续")
            }
            Waiting if self.step == 0 => Wait("等待前台登录器和匹配的窗口尺寸"),
            Waiting => Manual("登录器已关闭、重建或尺寸改变，请手动确认当前进度"),
            Controller | Away => Wait("自动暂停 · 切回原登录器后自动复核，无需点继续"),
            Unfocused => Wait("自动暂停 · 焦点恢复后自动复核"),
            Disabled if self.step == 0 => Wait("登录器暂不可用，等待自检或初始化结束"),
            Redrawing if self.step == 0 => Wait("等待登录器完成窗口重绘"),
            Disabled => Wait("自动暂停 · 等待登录器重新可用"),
            Redrawing => Wait("自动暂停 · 窗口重绘后自动复核"),
            Hidden => Wait("自动暂停 · 请恢复登录器窗口"),
            Occluded => Wait("自动暂停 · 移开遮挡后自动复核"),
            MappingFailed => Wait("自动暂停 · 无法定位目标，等待坐标恢复"),
            Page(target, view) => {
                if self.window.is_some_and(|window| window != target.window) {
                    return Manual("登录器已重建，请手动确认进度，不会重发点击");
                }
                self.window = Some(target.window);
                if view == LoginView::Sensitive {
                    return Manual("发现安全验证或扫码提示，请在登录器中手动完成");
                }
                match (self.step, view) {
                    (_, LoginView::Waiting(reason)) => return Wait(reason),
                    (0 | 1, LoginView::Ready | LoginView::DirectQuick) => {}
                    (
                        2,
                        LoginView::Quick {
                            needs_switch: true, ..
                        },
                    ) if !self.switch_sent => {
                        return Wait("未识别到返回普通登录标识，等待完整快捷页")
                    }
                    (2, LoginView::Quick { .. }) | (3, LoginView::Region) => {}
                    _ => return Wait("预期页面或所选目标不明确，请在官方登录器中处理"),
                }
                if previous != Some((target, view)) {
                    self.previous = Some((target, view));
                    return Wait("已识别目标，正在复核焦点和按钮");
                }
                if view == LoginView::DirectQuick {
                    self.step = 2;
                    self.started = now;
                    return Wait("已在快捷登录页，跳过切换并重新核验确认键");
                }
                Send(target)
            }
        }
    }

    // 发出后只识别下一页，永远不退回上一步补点。
    pub fn sent(&mut self, now: Duration) {
        self.switch_sent = self.step == 1;
        self.step += 1;
        self.started = now;
        self.previous = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Action::*;
    use Sample::*;

    const NOW: Duration = Duration::ZERO;

    fn target(pid: u32) -> Target {
        Target {
            window: Window {
                hwnd: HWND(1 as _),
                pid,
            },
            child: HWND(2 as _),
            coords: LPARAM(42),
        }
    }

    fn ready() -> Sample {
        Page(target(1), LoginView::Ready)
    }

    #[test]
    fn fast_and_slow_pages_require_two_matches_and_never_replay() {
        for delay in [NOW, Duration::from_secs(90)] {
            let mut flow = Flow::default();
            let mut now = NOW;
            for index in 0..STEPS.len() {
                assert_eq!(flow.step, index);
                now += delay;
                for _ in 0..3 {
                    assert!(matches!(
                        flow.poll(Page(target(1), LoginView::Waiting("等待切页")), now),
                        Wait(_)
                    ));
                }
                let page = match index {
                    2 => Page(
                        target(1),
                        LoginView::Quick {
                            row: 312,
                            needs_switch: true,
                        },
                    ),
                    3 => Page(target(1), LoginView::Region),
                    _ => ready(),
                };
                assert!(matches!(flow.poll(page, now), Wait(_)));
                assert_eq!(flow.poll(page, now), Send(target(1)));
                flow.sent(now);
            }
            for _ in 0..3 {
                assert!(matches!(flow.poll(ready(), now), Wait(_)));
            }
            assert_eq!(flow.poll(Client, now), Complete);
        }
    }

    #[test]
    fn automatic_wait_never_needs_resume_but_requires_two_new_matches() {
        for sample in [
            Away,
            Controller,
            Unfocused,
            Occluded,
            Disabled,
            Redrawing,
            Hidden,
            MappingFailed,
        ] {
            let mut flow = Flow::default();
            for obs in [ready(), sample, sample, ready()] {
                assert!(matches!(flow.poll(obs, NOW), Wait(_)));
            }
            assert_eq!(flow.poll(ready(), NOW), Send(target(1)));
            flow.sent(NOW);
            assert!(matches!(flow.poll(sample, NOW), Wait(_)));
            assert!(matches!(
                flow.poll(Page(target(2), LoginView::Ready), NOW),
                Manual(_)
            ));
        }
    }

    #[test]
    fn replay_startup_and_both_stalled_transitions_without_duplicate_dispatch() {
        for (blocked, second, interrupted) in [(5, 37, false), (4, 25, true)] {
            let mut f = Flow::default();
            let at = Duration::from_secs;
            for obs in [Disabled, Redrawing, Occluded, Unfocused] {
                assert!(matches!(f.poll(obs, at(blocked)), Wait(_)));
            }
            for t in [second - 1, second] {
                assert!(matches!(f.poll(ready(), at(t)), Wait(_)));
                assert_eq!(f.poll(ready(), at(t)), Send(target(1)));
                f.sent(at(t));
            }
            let old = Page(target(1), LoginView::Waiting("仍在普通登录页"));
            for t in 0..10 {
                assert!(matches!(f.poll(old, at(second + t)), Wait(_)));
            }
            if interrupted {
                assert!(matches!(f.poll(Away, at(second + 10)), Wait(_)));
                assert!(matches!(f.poll(old, at(second + 11)), Wait(_)));
                assert!(matches!(f.poll(Away, at(second + 120)), Manual(_)));
            } else {
                assert!(matches!(f.poll(old, at(second + 32)), Wait(_)));
            }
            assert_eq!(f.step, 2);
        }
    }

    #[test]
    fn direct_quick_needs_stability_and_selected_account_on_new_target() {
        for step in [0, 1] {
            let mut f = Flow {
                step,
                ..Flow::default()
            };
            let direct = Page(target(1), LoginView::DirectQuick);
            for obs in [ready(), direct, Away, direct] {
                assert!(matches!(f.poll(obs, NOW), Wait(_)));
                assert_eq!(f.step, step);
            }
            assert!(matches!(f.poll(direct, NOW), Wait(_)));
            assert_eq!(f.step, 2);
            let next = Target {
                coords: LPARAM(81),
                ..target(1)
            };
            let page = Page(
                next,
                LoginView::Quick {
                    row: 312,
                    needs_switch: false,
                },
            );
            for obs in [page, Occluded, page] {
                assert!(matches!(f.poll(obs, NOW), Wait(_)));
            }
            for obs in [Controller, page, Away, page] {
                assert!(matches!(f.poll(obs, NOW), Wait(_)));
            }
            assert_eq!(f.poll(page, NOW), Send(next));
        }
    }

    #[test]
    fn update_or_recreation_cannot_replay_a_sent_step() {
        let rebuilt = Page(target(2), LoginView::Ready);
        for sample in [
            Updating,
            Page(target(1), LoginView::Updating),
            rebuilt,
            Waiting,
        ] {
            let mut flow = Flow::default();
            for obs in [ready(), Updating, rebuilt, Updating, ready()] {
                assert!(matches!(flow.poll(obs, NOW), Wait(_)));
            }
            assert_eq!(flow.poll(ready(), NOW), Send(target(1)));
            flow.sent(NOW);
            assert!(matches!(flow.poll(sample, NOW), Manual(_)));
        }
    }

    #[test]
    fn missing_marker_needs_sent_switch_and_stable_selected_row() {
        let page = |row| {
            Page(
                target(1),
                LoginView::Quick {
                    row,
                    needs_switch: true,
                },
            )
        };
        let mut direct = Flow::default();
        let full = Page(target(1), LoginView::DirectQuick);
        for obs in [full, full, page(312), page(312), page(312)] {
            assert!(matches!(direct.poll(obs, NOW), Wait(_)));
        }
        let mut flow = Flow {
            step: 1,
            window: Some(target(1).window),
            ..Flow::default()
        };
        flow.sent(NOW);
        for obs in [
            page(312),
            page(346),
            Away,
            page(346),
            Occluded,
            page(346),
            page(312),
        ] {
            assert!(matches!(flow.poll(obs, NOW), Wait(_)));
        }
        assert_eq!(flow.poll(page(312), NOW), Send(target(1)));
        flow.sent(NOW);
        for _ in 0..3 {
            assert!(matches!(flow.poll(page(312), NOW), Wait(_)));
        }
    }

    #[test]
    fn wrong_page_missing_selection_or_sensitive_verification_cannot_send() {
        for step in [2, 3] {
            let mut flow = Flow {
                step,
                ..Flow::default()
            };
            let wrong = if step == 2 {
                LoginView::Region
            } else {
                LoginView::Quick {
                    row: 312,
                    needs_switch: false,
                }
            };
            for view in [
                wrong,
                wrong,
                LoginView::Ready,
                LoginView::Ready,
                LoginView::Waiting("未确认选择"),
            ] {
                assert!(matches!(flow.poll(Page(target(1), view), NOW), Wait(_)));
            }
            assert!(matches!(
                flow.poll(Page(target(1), LoginView::Sensitive), NOW),
                Manual(_)
            ));
        }
    }

    #[test]
    fn timeout_also_covers_pause_and_final_client_wait() {
        for step in 0..=STEPS.len() {
            let mut flow = Flow {
                step,
                window: Some(target(1).window),
                ..Flow::default()
            };
            assert!(matches!(flow.poll(ready(), NOW), Wait(_)));
            assert!(flow.expired(TIMEOUT));
            assert!(matches!(flow.poll(ready(), TIMEOUT), Manual(_)));
        }
    }
}
