mod login_screen;

use login_screen::{LoginScreen, LoginView};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::time::{Duration, Instant};
use sysinfo::{Pid, ProcessesToUpdate, System};
use tauri::{AppHandle, Emitter, State};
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
    running: Arc<AtomicBool>,
    cancelled: Arc<AtomicBool>,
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
    delay_seconds: u64,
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
            || step.delay_seconds > 120
        {
            return Err(format!(
                "{}：点击位置或等待时间无效，请重新录制",
                step.label
            ));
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
pub async fn capture_lol_click(
    root: PathBuf,
    label: String,
    delay_seconds: u64,
) -> Result<ClickStep, String> {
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
            delay_seconds,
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

fn find_window(step: &ClickStep, system: &System) -> Result<Option<HWND>, String> {
    unsafe {
        let window = GetForegroundWindow();
        let mut pid = 0;
        GetWindowThreadProcessId(window, Some(&mut pid));
        if !system
            .process(Pid::from_u32(pid))
            .and_then(|process| process.exe())
            .is_some_and(|path| same_path(path, &step.executable))
        {
            return Ok(None);
        }
        let mut rect = RECT::default();
        GetClientRect(window, &mut rect).map_err(|error| error.to_string())?;
        Ok((rect.right == step.width && rect.bottom == step.height).then_some(window))
    }
}

fn emit(app: &AppHandle, message: &str) -> Result<(), String> {
    app.emit("lol-launch-status", message)
        .map_err(|error| error.to_string())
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

// 首次点击前允许登录器自行重启。换窗或按钮消失后，之前累计的等待时间作废。
fn stable_login(
    ready: &mut Option<(HWND, Duration)>,
    current: Option<HWND>,
    view: LoginView,
    now: Duration,
    delay: Duration,
) -> Option<HWND> {
    let Some(window) = current.filter(|_| view == LoginView::Ready) else {
        *ready = None;
        return None;
    };
    if let Some((previous, since)) = *ready {
        if window == previous {
            return (now - since >= delay).then_some(window);
        }
    }
    *ready = Some((window, now));
    None
}

fn click_target(step: &ClickStep, window: HWND) -> Result<(HWND, LPARAM), String> {
    unsafe {
        if GetForegroundWindow() != window
            || IsIconic(window).as_bool()
            || !IsWindowVisible(window).as_bool()
            || !IsWindowEnabled(window).as_bool()
        {
            return Err("LOL 登录器不在前台或不可操作，已停止点击".into());
        }
        let mut info = GUITHREADINFO {
            cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
            ..Default::default()
        };
        GetGUIThreadInfo(0, &mut info).map_err(|e| e.to_string())?;
        if info.hwndActive != window || GetAncestor(info.hwndFocus, GA_ROOT) != window {
            return Err("焦点不在 LOL 登录器内，已停止点击".into());
        }
        let mut point = POINT {
            x: step.x,
            y: step.y,
        };
        ClientToScreen(window, &mut point)
            .ok()
            .map_err(|error| error.to_string())?;
        let target = WindowFromPoint(point);
        if GetAncestor(target, GA_ROOT) != window {
            return Err("目标按钮被其他窗口遮挡，已停止点击".into());
        }
        ScreenToClient(target, &mut point)
            .ok()
            .map_err(|error| error.to_string())?;
        let coords = LPARAM(((point.y as u16 as usize) << 16 | point.x as u16 as usize) as isize);
        Ok((target, coords))
    }
}

fn click(
    step: &ClickStep,
    window: HWND,
    screen: &mut LoginScreen,
    cancelled: &AtomicBool,
) -> Result<(), String> {
    let (target, coords) = click_target(step, window)?;
    match screen.inspect(window, step)? {
        LoginView::Updating => return Err("登录器正在更新，已停止点击".into()),
        LoginView::Waiting => {
            return Err(format!(
                "{}：未识别到对应按钮或坐标不在按钮内，已停止引导",
                step.label
            ))
        }
        LoginView::Ready => {}
    }
    if click_target(step, window)? != (target, coords) {
        return Err("登录器目标已变化，已停止点击".into());
    }
    check_cancel(cancelled)?;
    // 定向发送给命中按钮的子窗口，避免切换前台时全局鼠标输入落到网页。
    unsafe {
        PostMessageW(target, WM_LBUTTONDOWN, WPARAM(1), coords).map_err(|e| e.to_string())?;
        PostMessageW(target, WM_LBUTTONUP, WPARAM(0), coords).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn run(app: &AppHandle, config: &LaunchConfig, cancelled: &AtomicBool) -> Result<String, String> {
    validate_steps(config)?;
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
    let mut screen = LoginScreen::load(&config.root)?;
    let first = &config.steps[0];
    emit(app, "等待 LOL 登录器进入登录页，请保持登录器在前台…")?;
    let started = Instant::now();
    let delay = Duration::from_secs(first.delay_seconds);
    let mut previous = LoginView::Waiting;
    let mut ready = None;
    let window = loop {
        check_cancel(cancelled)?;
        let system = process_system();
        let installing = installing_update(
            &config.root,
            system.processes().values().filter_map(|p| p.exe()),
        )?;
        let current = find_window(first, &system)?;
        let view = if installing {
            LoginView::Updating
        } else if let Some(window) = current {
            if !ace_ready(&ace, &system)? {
                start_program(&ace)?;
            }
            screen.inspect(window, first)?
        } else {
            LoginView::Waiting
        };
        if view != previous {
            match view {
                LoginView::Updating => emit(app, "等待 LOL 更新完成，期间不会点击…")?,
                LoginView::Waiting => emit(app, "等待前台登录器显示登录按钮…")?,
                LoginView::Ready => emit(
                    app,
                    &format!(
                        "{}：已识别按钮，等待 {} 秒后复核",
                        first.label, first.delay_seconds
                    ),
                )?,
            }
            previous = view;
        }
        if let Some(window) = stable_login(&mut ready, current, view, started.elapsed(), delay) {
            break window;
        }
        if started.elapsed() >= Duration::from_secs(120) + delay {
            return Err("等待登录页超时，未执行点击，请检查更新进度和登录器窗口".into());
        }
        wait(cancelled, Duration::from_millis(500))?;
    };
    click(first, window, &mut screen, cancelled)?;
    emit(app, &format!("已发送点击：{}", first.label))?;
    for step in &config.steps[1..] {
        emit(
            app,
            &format!("{}：等待 {} 秒后检查按钮", step.label, step.delay_seconds),
        )?;
        let delay = Duration::from_secs(step.delay_seconds);
        let started = Instant::now();
        loop {
            check_cancel(cancelled)?;
            let system = process_system();
            if installing_update(
                &config.root,
                system.processes().values().filter_map(|p| p.exe()),
            )? {
                return Err("LOL 正在安装更新，已停止引导".into());
            }
            if find_window(step, &system)? != Some(window) {
                return Err(format!(
                    "{}：登录器失焦、重建或大小改变，已停止引导",
                    step.label
                ));
            }
            if !ace_ready(&ace, &system)? {
                start_program(&ace)?;
            }
            if started.elapsed() >= delay {
                break;
            }
            wait(cancelled, Duration::from_millis(500))?;
        }
        click(step, window, &mut screen, cancelled)?;
        emit(app, &format!("已发送点击：{}", step.label))?;
    }
    emit(app, "点击完成，等待 LOL 客户端启动…")?;
    let started = Instant::now();
    loop {
        check_cancel(cancelled)?;
        let system = process_system();
        if !ace_ready(&ace, &system)? {
            start_program(&ace)?;
        }
        if system
            .processes()
            .values()
            .any(|process| process.exe().is_some_and(|path| same_path(path, &client)))
        {
            return Ok("LOL 客户端进程已启动，内置 ACE 路径已确认；引导结束".into());
        }
        if started.elapsed() > Duration::from_secs(120) {
            return Err("点击完成后 120 秒内未检测到 LOL 客户端，请检查登录或大区选择".into());
        }
        wait(cancelled, Duration::from_secs(1))?;
    }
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
    state.cancelled.store(false, Ordering::SeqCst);
    let cancelled = state.cancelled.clone();
    let result = tauri::async_runtime::spawn_blocking(move || run(&app, &config, &cancelled)).await;
    state.running.store(false, Ordering::SeqCst);
    result.map_err(|error| error.to_string())?
}

#[tauri::command]
pub fn cancel_lol_origin(state: State<'_, LauncherState>) {
    state.cancelled.store(true, Ordering::SeqCst);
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
            delay_seconds: 2,
        };
        let config = |step| LaunchConfig {
            root: "D:/LOL".into(),
            steps: vec![step],
        };
        assert!(validate_steps(&config(step.clone())).is_err());
        step.executable = "D:/LOL/Launcher/qbblinktrial/browser.exe".into();
        assert!(validate_steps(&config(step.clone())).is_err());
        step.executable = "D:/LOL/Launcher/Client.exe".into();
        assert!(click_target(&step, unsafe {
            windows::Win32::UI::WindowsAndMessaging::GetDesktopWindow()
        })
        .is_err());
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
    fn startup_waits_for_stable_login_after_update_or_restart() {
        let mut ready = None;
        let first = HWND(1 as _);
        let second = HWND(2 as _);
        let mut poll = |window, view, seconds| {
            stable_login(
                &mut ready,
                window,
                view,
                Duration::from_secs(seconds),
                Duration::from_secs(8),
            )
        };
        assert_eq!(poll(Some(first), LoginView::Ready, 0), None);
        assert_eq!(poll(Some(first), LoginView::Updating, 8), None);
        assert_eq!(poll(None, LoginView::Waiting, 45), None);
        assert_eq!(poll(Some(first), LoginView::Ready, 46), None);
        assert_eq!(poll(Some(second), LoginView::Ready, 54), None);
        assert_eq!(poll(Some(second), LoginView::Ready, 61), None);
        assert_eq!(poll(Some(second), LoginView::Ready, 62), Some(second));
    }

    #[test]
    fn cancellation_interrupts_wait_without_clicking() {
        assert!(wait(&AtomicBool::new(true), Duration::from_secs(20)).is_err());
    }
}
