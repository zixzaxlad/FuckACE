mod diagnostics;
mod flow;
mod login_screen;

use diagnostics::Diagnostics;
use flow::{Action, Flow, Sample, Target, Window, STEPS};
use login_screen::{LoginScreen, LoginView, Matches};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{
    atomic::{AtomicBool, AtomicU64, Ordering},
    Arc,
};
use std::time::{Duration, Instant};
use sysinfo::{Pid, ProcessesToUpdate, System};
use tauri::{AppHandle, Emitter, Manager, State};
use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{ClientToScreen, ScreenToClient};
use windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled;
use windows::Win32::UI::WindowsAndMessaging::{
    GetAncestor, GetClientRect, GetCursorPos, GetForegroundWindow, GetGUIThreadInfo,
    GetWindowThreadProcessId, IsIconic, IsWindowVisible, PostMessageW, WindowFromPoint, GA_ROOT,
    GUITHREADINFO, WM_LBUTTONDOWN, WM_LBUTTONUP,
};

#[derive(Default)]
pub struct LauncherState {
    running: AtomicBool,
    control: Arc<Control>,
}

#[derive(Default)]
struct Control {
    cancelled: AtomicBool,
    pause: AtomicBool,
    resume_id: AtomicU64,
}

impl Control {
    fn wait_for_resume(&self, id: u64, flow: &Flow, start: Instant) -> Result<bool, String> {
        // 手动暂停期间不轮询窗口，只有对应的用户命令可恢复。
        while self.resume_id.load(Ordering::SeqCst) == id {
            if flow.expired(start.elapsed()) {
                return Ok(false);
            }
            wait(&self.cancelled, Duration::from_millis(100))?;
        }
        Ok(true)
    }

    fn resume(&self, id: u64) -> Result<(), String> {
        self.resume_id
            .compare_exchange(id, 0, Ordering::SeqCst, Ordering::SeqCst)
            .map(|_| ())
            .map_err(|_| "当前暂停已结束，请确认登录器状态".into())
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct LaunchStatus<'a> {
    message: &'a str,
    resume_id: Option<u64>,
    can_pause: bool,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClickStep {
    label: String,
    executable: PathBuf,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchConfig {
    root: PathBuf,
    steps: Vec<ClickStep>,
}

fn same_path(left: &Path, right: &Path) -> bool {
    left.to_string_lossy()
        .replace('/', "\\")
        .eq_ignore_ascii_case(&right.to_string_lossy().replace('/', "\\"))
}

fn process_system() -> System {
    let mut system = System::new();
    system.refresh_processes(ProcessesToUpdate::All, true);
    system
}

fn window_executable(window: HWND, system: &System) -> Result<PathBuf, String> {
    let mut pid = 0;
    unsafe {
        GetWindowThreadProcessId(window, Some(&mut pid));
    }
    system
        .process(Pid::from_u32(pid))
        .and_then(|process| process.exe())
        .map(Path::to_path_buf)
        .ok_or_else(|| "无法读取目标窗口的程序路径，请以管理员身份运行".to_string())
}

fn validate_steps(config: &LaunchConfig) -> Result<(), String> {
    if config.steps.is_empty() {
        return Err("请先录制快捷登录、选择大区和进入游戏的点击步骤".into());
    }
    for step in &config.steps {
        if !same_path(&step.executable, &config.root.join("Launcher/Client.exe")) {
            return Err(format!(
                "{}：录制窗口不是当前 LOL 原生登录器，请重新录制",
                step.label
            ));
        }
        if step.width <= 0
            || step.height <= 0
            || step.x < 0
            || step.y < 0
            || step.x >= step.width
            || step.y >= step.height
        {
            return Err(format!("{}：点击位置无效，请重新录制", step.label));
        }
    }
    Ok(())
}

#[tauri::command]
pub fn get_running_lol_root() -> Result<PathBuf, String> {
    let system = process_system();
    for process in system.processes().values() {
        if process.name().eq_ignore_ascii_case("Client.exe") {
            if let Some(path) = process.exe() {
                if let Some(root) = path.parent().and_then(Path::parent) {
                    if root
                        .join("Game/AntiCheatExpert/SGuard/x64/SGuard64.exe")
                        .is_file()
                    {
                        return Ok(root.to_path_buf());
                    }
                }
            }
        }
    }
    Err("未找到运行中的 LOL 原生登录器，请填写游戏根目录，或打开登录器后重试".into())
}

#[tauri::command]
pub async fn capture_lol_click(root: PathBuf, label: String) -> Result<ClickStep, String> {
    // 留出时间让用户切到登录器，只记录鼠标位置，不执行点击。
    tokio::time::sleep(Duration::from_secs(5)).await;
    let mut point = POINT::default();
    unsafe {
        GetCursorPos(&mut point).map_err(|error| error.to_string())?;
        let window = GetAncestor(WindowFromPoint(point), GA_ROOT);
        let executable = window_executable(window, &process_system())?;
        let mut rect = RECT::default();
        GetClientRect(window, &mut rect).map_err(|error| error.to_string())?;
        ScreenToClient(window, &mut point)
            .ok()
            .map_err(|error| error.to_string())?;
        let step = ClickStep {
            label,
            executable,
            x: point.x,
            y: point.y,
            width: rect.right,
            height: rect.bottom,
        };
        validate_steps(&LaunchConfig {
            root,
            steps: vec![step.clone()],
        })?;
        Ok(step)
    }
}

fn installing_update<'a>(
    root: &Path,
    paths: impl Iterator<Item = &'a Path>,
) -> Result<bool, String> {
    let client = root.join("LeagueClient/LeagueClient.exe");
    let installer = root.join("Launcher/tcls/UpdateInstaller.exe");
    // TinyDL 和 TenioDL 也用于启动检查，不能单凭下载进程判定正在安装。
    let mut installing = false;
    for path in paths {
        if same_path(path, &client) {
            return Err("LOL 客户端已启动，已停止登录操作".into());
        }
        installing |= same_path(path, &installer);
    }
    Ok(installing)
}

fn status(
    app: &AppHandle,
    message: &str,
    resume_id: Option<u64>,
    can_pause: bool,
) -> Result<(), String> {
    app.emit(
        "lol-launch-status",
        LaunchStatus {
            message,
            resume_id,
            can_pause,
        },
    )
    .map_err(|error| error.to_string())
}

fn emit(app: &AppHandle, message: &str) -> Result<(), String> {
    status(app, message, None, false)
}

fn check_cancel(cancelled: &AtomicBool) -> Result<(), String> {
    if cancelled.load(Ordering::SeqCst) {
        Err("已取消引导；已启动的登录器和 ACE 保持运行".into())
    } else {
        Ok(())
    }
}

fn wait(cancelled: &AtomicBool, duration: Duration) -> Result<(), String> {
    let start = Instant::now();
    while start.elapsed() < duration {
        check_cancel(cancelled)?;
        std::thread::sleep(Duration::from_millis(100));
    }
    check_cancel(cancelled)
}

fn ace_ready(ace: &Path, system: &System) -> Result<bool, String> {
    let mut found = false;
    for process in system.processes().values() {
        if process.name().eq_ignore_ascii_case("SGuard64.exe") {
            let path = process
                .exe()
                .ok_or("无法确认现有 ACE 的路径，请以管理员身份运行")?;
            if !same_path(path, ace) {
                return Err(format!(
                    "其他 ACE 正在运行，请先退出对应游戏：{}",
                    path.display()
                ));
            }
            found = true;
        }
    }
    Ok(found)
}

fn start_program(path: &Path) -> Result<(), String> {
    Command::new(path)
        .current_dir(path.parent().unwrap())
        .spawn()
        .map_err(|error| format!("无法启动 {}：{}", path.display(), error))?;
    Ok(())
}

fn click_target(step: &ClickStep, window: Window) -> Result<Target, Sample> {
    unsafe {
        let hwnd = window.hwnd;
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid != window.pid || GetForegroundWindow() != hwnd {
            return Err(Sample::Away);
        }
        let mut rect = RECT::default();
        if GetClientRect(hwnd, &mut rect).is_err()
            || rect.right != step.width
            || rect.bottom != step.height
        {
            return Err(Sample::Waiting);
        }
        if IsIconic(hwnd).as_bool() || !IsWindowVisible(hwnd).as_bool() {
            return Err(Sample::Hidden);
        }
        if !IsWindowEnabled(hwnd).as_bool() {
            return Err(Sample::Disabled);
        }
        let mut info = GUITHREADINFO {
            cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
            ..Default::default()
        };
        if GetGUIThreadInfo(0, &mut info).is_err()
            || info.hwndActive != hwnd
            || GetAncestor(info.hwndFocus, GA_ROOT) != hwnd
        {
            return Err(Sample::Unfocused);
        }
        let mut point = POINT {
            x: step.x,
            y: step.y,
        };
        if !ClientToScreen(hwnd, &mut point).as_bool() {
            return Err(Sample::MappingFailed);
        }
        let child = WindowFromPoint(point);
        let mut child_pid = 0;
        GetWindowThreadProcessId(child, Some(&mut child_pid));
        if child_pid != window.pid || GetAncestor(child, GA_ROOT) != hwnd {
            return Err(Sample::Occluded);
        }
        if !IsWindowEnabled(child).as_bool() {
            return Err(Sample::Disabled);
        }
        if !ScreenToClient(child, &mut point).as_bool() {
            return Err(Sample::MappingFailed);
        }
        let coords = LPARAM(((point.y as u16 as usize) << 16 | point.x as u16 as usize) as isize);
        Ok(Target {
            window,
            child,
            coords,
        })
    }
}

fn observe(
    config: &LaunchConfig,
    flow: &Flow,
    screen: &mut LoginScreen,
    matched: &mut Option<Matches>,
) -> Result<Sample, String> {
    let system = process_system();
    let client = config.root.join("LeagueClient/LeagueClient.exe");
    if system
        .processes()
        .values()
        .filter_map(|p| p.exe())
        .any(|path| same_path(path, &client))
    {
        return Ok(Sample::Client);
    }
    if flow.step == STEPS.len() {
        return Ok(Sample::Waiting);
    }
    if installing_update(
        &config.root,
        system.processes().values().filter_map(|p| p.exe()),
    )? {
        return Ok(Sample::Updating);
    }
    let step = &config.steps[flow.step];
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.is_invalid() {
        return Ok(Sample::Unfocused);
    }
    let mut pid = 0;
    unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
    }
    if pid == std::process::id() {
        return Ok(Sample::Controller);
    }
    if !system
        .process(Pid::from_u32(pid))
        .and_then(|p| p.exe())
        .is_some_and(|path| same_path(path, &step.executable))
    {
        return Ok(Sample::Away);
    }
    drop(system);
    let window = Window { hwnd, pid };
    let target = match click_target(step, window) {
        Ok(target) => target,
        Err(sample) => return Ok(sample),
    };
    let (view, flags) = screen.inspect(hwnd, step)?;
    match click_target(step, window) {
        Ok(current) if current == target => {
            *matched = flags;
            Ok(Sample::Page(target, view))
        }
        Ok(_) => Ok(Sample::Redrawing),
        Err(sample) => Ok(sample),
    }
}

fn post_click(target: Target) -> Result<(), String> {
    // 只向复核过的目标窗口定向投递。即使只发出按下消息也不重试。
    unsafe {
        for (msg, flags) in [(WM_LBUTTONDOWN, 1), (WM_LBUTTONUP, 0)] {
            PostMessageW(target.child, msg, WPARAM(flags), target.coords)
                .map_err(|e| format!("点击结果不确定，请手动确认，不会重试：{e}"))?;
        }
    }
    Ok(())
}

fn guide(
    app: &AppHandle,
    config: &LaunchConfig,
    control: &Control,
    log: &mut Diagnostics,
) -> Result<String, String> {
    static NEXT_RESUME_ID: AtomicU64 = AtomicU64::new(1);
    let mut screen = LoginScreen::load(&config.root)?;
    let mut flow = Flow::default();
    let start = Instant::now();
    let mut last = String::new();
    loop {
        check_cancel(&control.cancelled)?;
        let index = flow.step.min(STEPS.len() - 1);
        let step = &config.steps[index];
        let label = format!("{}/4 {}", index + 1, step.label);
        let mut matched = None;
        let sample = observe(config, &flow, &mut screen, &mut matched)?;
        let action = if flow.step < STEPS.len() && control.pause.swap(false, Ordering::SeqCst) {
            flow.pause("手动暂停，点继续后请切回原登录器")
        } else {
            flow.poll(sample, start.elapsed())
        };
        // 投递前再检查一次，失焦或遮挡时丢弃本轮识别结果。
        let action = match action {
            Action::Send(target) => match click_target(step, target.window) {
                Ok(current) if current == target => action,
                Ok(_) => flow.poll(Sample::Redrawing, start.elapsed()),
                Err(reason) => flow.poll(reason, start.elapsed()),
            },
            _ => action,
        };
        match action {
            Action::Complete => return Ok("已检测到 LOL 客户端进程，停止引导".into()),
            Action::Manual(reason) => {
                log.record(index + 1, reason, matched)?;
                return Err(format!("{label} · {reason}"));
            }
            Action::Wait(reason) => {
                log.record(index + 1, reason, matched)?;
                let text = format!("{label} · {reason}");
                if text != last {
                    status(app, &text, None, flow.step < STEPS.len())?;
                    last = text;
                }
            }
            Action::Pause(reason) => {
                log.record(index + 1, "用户主动暂停", matched)?;
                let id = NEXT_RESUME_ID.fetch_add(1, Ordering::SeqCst);
                control.resume_id.store(id, Ordering::SeqCst);
                status(app, &format!("{label} · {reason}"), Some(id), false)?;
                if !control.wait_for_resume(id, &flow, start)? {
                    log.record(index + 1, "手动暂停超时", None)?;
                    return Err(format!("{label} · 暂停超时，请在登录器中手动完成"));
                }
                log.record(index + 1, "用户已恢复引导", None)?;
                last.clear();
            }
            Action::Send(target) => {
                check_cancel(&control.cancelled)?;
                if control.pause.load(Ordering::SeqCst) {
                    continue;
                }
                if let Err(err) = post_click(target) {
                    log.record(index + 1, "点击结果未知，不会重试", matched)?;
                    return Err(err);
                }
                flow.sent(start.elapsed());
                log.record(index + 1, "已投递，等待结果", matched)?;
                emit(app, &format!("{label} · 已发送一次，等待确认结果"))?;
            }
        }
        wait(&control.cancelled, Duration::from_millis(300))?;
    }
}

fn run(app: &AppHandle, config: &LaunchConfig, control: &Control) -> Result<String, String> {
    let dir = app.path().app_local_data_dir().map_err(|e| e.to_string())?;
    let mut log = Diagnostics::begin(&dir).map_err(|e| format!("无法创建本地引导诊断：{e}"))?;
    log.record(1, "开始引导", None)?;
    let result = launch(app, config, control, &mut log);
    if control.cancelled.load(Ordering::SeqCst) {
        log.record(log.step(), "已取消", None)?;
    } else if result.is_ok() {
        log.record(log.step(), "客户端已启动", None)?;
    }
    result
}

fn launch(
    app: &AppHandle,
    config: &LaunchConfig,
    control: &Control,
    log: &mut Diagnostics,
) -> Result<String, String> {
    let cancelled = &control.cancelled;
    validate_steps(config)?;
    if !config
        .steps
        .iter()
        .map(|step| step.label.as_str())
        .eq(STEPS)
    {
        return Err("登录步骤不完整或顺序有误，请恢复四步预设".into());
    }
    let launcher = config.root.join("Launcher/Client.exe");
    let client = config.root.join("LeagueClient/LeagueClient.exe");
    let ace = config
        .root
        .join("Game/AntiCheatExpert/SGuard/x64/SGuard64.exe");
    for path in [&launcher, &client, &ace] {
        if !path.is_file() {
            return Err(format!("游戏文件不存在：{}", path.display()));
        }
    }
    let started = Instant::now();
    let mut system = process_system();
    if installing_update(
        &config.root,
        system.processes().values().filter_map(|p| p.exe()),
    )? {
        log.record(1, "等待更新完成", None)?;
        emit(app, "等待 LOL 安装程序退出，期间不会点击…")?;
        loop {
            wait(cancelled, Duration::from_millis(500))?;
            system = process_system();
            if !installing_update(
                &config.root,
                system.processes().values().filter_map(|p| p.exe()),
            )? {
                break;
            }
            if started.elapsed() >= Duration::from_secs(120) {
                return Err("安装程序仍在运行，已停止引导".into());
            }
        }
    }
    crate::game_mode::ensure_enabled(app)?;
    emit(app, "正在启动游戏内置 ACE…")?;
    if !ace_ready(&ace, &system)? {
        start_program(&ace)?;
    }
    let started = Instant::now();
    while !ace_ready(&ace, &process_system())? {
        if started.elapsed() > Duration::from_secs(20) {
            return Err("内置 ACE 未在 20 秒内启动".into());
        }
        wait(cancelled, Duration::from_millis(500))?;
    }
    emit(app, &format!("ACE 路径已确认：{}", ace.display()))?;
    let launcher_open = system
        .processes()
        .values()
        .any(|process| process.exe().is_some_and(|path| same_path(path, &launcher)));
    if !launcher_open {
        start_program(&launcher)?;
    }
    guide(app, config, control, log)
}

#[tauri::command]
pub async fn start_lol_origin(
    app: AppHandle,
    state: State<'_, LauncherState>,
    config: LaunchConfig,
) -> Result<String, String> {
    state
        .running
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .map_err(|_| "已有 LOL 引导任务正在运行".to_string())?;
    let control = state.control.clone();
    control.cancelled.store(false, Ordering::SeqCst);
    control.pause.store(false, Ordering::SeqCst);
    let result = tauri::async_runtime::spawn_blocking(move || run(&app, &config, &control)).await;
    state.control.resume_id.store(0, Ordering::SeqCst);
    state.running.store(false, Ordering::SeqCst);
    result.map_err(|error| error.to_string())?
}

#[tauri::command]
pub fn pause_lol_origin(state: State<'_, LauncherState>) {
    state.control.pause.store(true, Ordering::SeqCst);
}

#[tauri::command]
pub fn resume_lol_origin(state: State<'_, LauncherState>, resume_id: u64) -> Result<(), String> {
    state.control.resume(resume_id)
}

#[tauri::command]
pub fn cancel_lol_origin(state: State<'_, LauncherState>) {
    state.control.cancelled.store(true, Ordering::SeqCst);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_existing_lol_ace_with_windows_path_separators() {
        let running =
            Path::new(r"E:\WeGameApps\英雄联盟\Game\AntiCheatExpert\SGuard\x64\SGuard64.exe");
        let expected = Path::new(r"E:\WeGameApps\英雄联盟")
            .join("Game/AntiCheatExpert/SGuard/x64/SGuard64.exe");
        assert!(same_path(running, &expected));
        assert!(!same_path(running, Path::new(r"C:\OtherGame\SGuard64.exe")));
    }

    #[test]
    fn rejects_click_outside_game_and_invalid_coordinates() {
        let mut step = ClickStep {
            label: "登录".into(),
            executable: "D:/Other/Client.exe".into(),
            x: 20,
            y: 20,
            width: 800,
            height: 600,
        };
        let config = |step| LaunchConfig {
            root: "D:/LOL".into(),
            steps: vec![step],
        };
        assert!(validate_steps(&config(step.clone())).is_err());
        step.executable = "D:/LOL/Launcher/qbblinktrial/browser.exe".into();
        assert!(validate_steps(&config(step.clone())).is_err());
        step.executable = "D:/LOL/Launcher/Client.exe".into();
        assert!(validate_steps(&config(step.clone())).is_ok());
        step.x = 800;
        assert!(validate_steps(&config(step)).is_err());
    }

    #[test]
    fn download_helpers_alone_do_not_mean_an_update_is_installing() {
        let root = Path::new("D:/LOL");
        let paths = [
            r"D:\LOL\Launcher\TinyDL.exe",
            "D:/LOL/Launcher/tcls/Tenio/TenioDL/TenioDL.exe",
            "D:/Other/Launcher/tcls/UpdateInstaller.exe",
        ];
        assert!(!installing_update(root, paths.iter().map(Path::new)).unwrap());
        let installer = Path::new("D:/LOL/Launcher/tcls/UpdateInstaller.exe");
        assert!(installing_update(root, [installer].into_iter()).unwrap());
        let client = Path::new("D:/LOL/LeagueClient/LeagueClient.exe");
        assert!(installing_update(root, [installer, client].into_iter()).is_err());
    }

    #[test]
    fn manual_pause_waits_for_explicit_continue_or_cancel_even_with_a_ready_page() {
        let control = Control::default();
        let mut flow = Flow::default();
        let target = Target {
            window: Window {
                hwnd: HWND(1 as _),
                pid: 1,
            },
            child: HWND(2 as _),
            coords: LPARAM(0),
        };
        let ready = Sample::Page(target, LoginView::Ready);
        assert!(matches!(flow.poll(ready, Duration::ZERO), Action::Wait(_)));
        assert!(matches!(flow.pause("手动暂停"), Action::Pause(_)));
        control.resume_id.store(42, Ordering::SeqCst);
        let expired = Instant::now() - flow::TIMEOUT;
        assert!(!control.wait_for_resume(42, &flow, expired).unwrap());
        assert_eq!(control.resume_id.load(Ordering::SeqCst), 42);
        control.resume(42).unwrap();
        assert!(control.wait_for_resume(42, &flow, Instant::now()).unwrap());
        assert!(matches!(flow.poll(ready, Duration::ZERO), Action::Wait(_)));
        assert_eq!(flow.poll(ready, Duration::ZERO), Action::Send(target));
        control.resume_id.store(43, Ordering::SeqCst);
        control.cancelled.store(true, Ordering::SeqCst);
        assert!(control.wait_for_resume(43, &flow, Instant::now()).is_err());
    }

    #[test]
    fn continue_is_single_use_and_cannot_release_a_later_pause() {
        let control = Control::default();
        control.resume_id.store(1, Ordering::SeqCst);
        assert!(control.resume(1).is_ok());
        assert!(control.resume(1).is_err());
        control.resume_id.store(2, Ordering::SeqCst);
        assert!(control.resume(1).is_err());
        assert!(control.resume(2).is_ok());
    }

    #[test]
    fn cancellation_interrupts_wait_without_clicking() {
        assert!(wait(&AtomicBool::new(true), Duration::from_secs(20)).is_err());
    }
}
