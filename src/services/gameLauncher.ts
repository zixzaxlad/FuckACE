import { invoke } from '@tauri-apps/api/core';

export interface ClickStep {
  label: string;
  executable: string;
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface LaunchStatus {
  message: string;
  resumeId: number | null;
  canPause: boolean;
}

export interface LaunchConfig {
  root: string;
  steps: ClickStep[];
}

// 用户提供的 3840×2160 截图，登录器客户区为 1920×1152。
export function screenshotSteps(root: string): ClickStep[] {
  const executable = `${root.replace(/[/\\]+$/, '')}\\Launcher\\Client.exe`;
  return [
    { label: 'QQ 登录', x: 1721, y: 482 },
    { label: '切换至快速登录', x: 1721, y: 923 },
    { label: '确定快捷登录', x: 1721, y: 842 },
    { label: '确认选择大区（艾欧尼亚）', x: 1371, y: 953 },
  ].map((step) => ({ ...step, executable, width: 1920, height: 1152 }));
}

const configKey = 'fuckace.lol-origin';

export function loadLaunchConfig(): LaunchConfig {
  const saved = localStorage.getItem(configKey);
  if (saved === null) return { root: '', steps: screenshotSteps('') };
  const config: LaunchConfig = JSON.parse(saved);
  for (const step of config.steps) {
    if ('delaySeconds' in step) delete step.delaySeconds;
  }
  return config;
}

export function saveLaunchConfig(config: LaunchConfig) {
  localStorage.setItem(configKey, JSON.stringify(config));
}

export function startLolOrigin(config: LaunchConfig) {
  return invoke<string>('start_lol_origin', { config });
}

export function pauseLolOrigin() {
  return invoke<void>('pause_lol_origin');
}

export function resumeLolOrigin(resumeId: number) {
  return invoke<void>('resume_lol_origin', { resumeId });
}

export function cancelLolOrigin() {
  return invoke<void>('cancel_lol_origin');
}

export function getRunningLolRoot() {
  return invoke<string>('get_running_lol_root');
}

export function captureLolClick(root: string, label: string) {
  return invoke<ClickStep>('capture_lol_click', { root, label });
}
