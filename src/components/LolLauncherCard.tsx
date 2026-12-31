import { useEffect, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import {
  Box,
  Button,
  Dialog,
  DialogActions,
  DialogContent,
  DialogTitle,
  TextField,
  Typography,
} from '@mui/material';
import {
  cancelLolOrigin,
  captureLolClick,
  getRunningLolRoot,
  loadLaunchConfig,
  saveLaunchConfig,
  screenshotSteps,
  startLolOrigin,
} from '../services/gameLauncher';
import { CloseIcon, PlaySolidIcon, StopSolidIcon } from './Icons';

interface LolLauncherCardProps {
  addLog: (message: string) => void;
}

const DEFAULT_STATUS_TEXT = '就绪 · QQ 需已登录，大区需已选为艾欧尼亚';
const PRESET_HINT_TEXT =
  '预设来自 4K 截图，登录器客户区为 1920×1152。QQ 需已登录，协议需已勾选，大区需已记住为艾欧尼亚。请保持登录器在前台。首次点击前如遇更新，会等待登录页就绪后继续。开始点击后如遇更新、失焦或按钮不符，会停止引导。窗口大小或缩放变化后可重新录制。';

export function LolLauncherCard({ addLog }: LolLauncherCardProps) {
  const [config, setConfig] = useState(loadLaunchConfig);
  const [running, setRunning] = useState(false);
  const [recording, setRecording] = useState<number | null>(null);
  const [status, setStatus] = useState(DEFAULT_STATUS_TEXT);
  const [error, setError] = useState(false);
  const [configOpen, setConfigOpen] = useState(false);

  useEffect(() => {
    const subscription = listen<string>('lol-launch-status', ({ payload }) => {
      setStatus(payload);
      addLog(`[LOL] ${payload}`);
    });
    return () => {
      void subscription.then((unlisten) => unlisten());
    };
  }, [addLog]);

  useEffect(() => {
    saveLaunchConfig(config);
  }, [config]);

  const reportError = (failure: unknown) => {
    setStatus(String(failure));
    setError(true);
    addLog(`[LOL] ${failure}`);
  };

  const launch = async () => {
    setRunning(true);
    setError(false);
    setStatus('正在检查启动环境…');
    try {
      const message = await startLolOrigin(config);
      setStatus(message);
      addLog(`[LOL] ${message}`);
    } catch (failure) {
      reportError(failure);
    } finally {
      setRunning(false);
    }
  };

  const detectRoot = async () => {
    try {
      const root = await getRunningLolRoot();
      setConfig({ root, steps: screenshotSteps(root) });
      setStatus(`游戏目录已读取：${root}`);
      setError(false);
    } catch (failure) {
      reportError(failure);
    }
  };

  const record = async (index: number) => {
    setRecording(index);
    setError(false);
    setStatus('5 秒后记录鼠标位置，请切到登录器并将鼠标停在对应按钮上（无需点击）');
    try {
      const step = config.steps[index];
      const captured = await captureLolClick(config.root, step.label, step.delaySeconds);
      setConfig((previous) => ({
        ...previous,
        steps: previous.steps.map((value, i) => (i === index ? captured : value)),
      }));
      setStatus(`已录制：${step.label}`);
    } catch (failure) {
      reportError(failure);
    } finally {
      setRecording(null);
    }
  };

  const busy = running || recording !== null;

  return (
    <>
      <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
        <div className="fa-sec-head" style={{ marginBottom: 0 }}>
          <span className="fa-sec-label">英雄联盟 · Origin 自动启动</span>
          <button
            type="button"
            className="fa-text-link"
            onClick={() => setConfigOpen(true)}
          >
            目录与坐标
          </button>
        </div>

        <p
          role="status"
          aria-live="polite"
          className="fa-row-sub"
          style={{
            margin: 0,
            fontSize: 11.5,
            lineHeight: 1.5,
            overflowWrap: 'anywhere',
            color: error ? 'var(--fa-danger)' : 'var(--fa-ink-2)',
          }}
        >
          {status}
        </p>

        <div style={{ display: 'flex', gap: 8 }}>
          <button
            type="button"
            className="fa-btn fa-btn-outline"
            style={{ flex: 1 }}
            disabled={busy || !config.root}
            onClick={() => {
              void launch();
            }}
          >
            <PlaySolidIcon />
            <span>{running ? '引导启动中...' : '一键启动'}</span>
          </button>

          {running && (
            <button
              type="button"
              className="fa-btn fa-btn-outline"
              onClick={() => {
                void cancelLolOrigin().catch(reportError);
              }}
            >
              <StopSolidIcon />
              <span>取消</span>
            </button>
          )}
        </div>

        {!config.root && (
          <div className="fa-row-sub">
            尚未设置 LOL 根目录，点击右上角「目录与坐标」配置。
          </div>
        )}
      </div>

      <Dialog
        open={configOpen}
        onClose={() => setConfigOpen(false)}
        maxWidth="sm"
        fullWidth
      >
        <DialogTitle>
          <Box display="flex" justifyContent="space-between" alignItems="center">
            <span>目录与点击设置 · 已内置截图中的四步操作</span>
            <button
              type="button"
              className="fa-icon-btn"
              aria-label="关闭"
              onClick={() => setConfigOpen(false)}
            >
              <CloseIcon />
            </button>
          </Box>
        </DialogTitle>

        <DialogContent dividers>
          <Box display="flex" flexDirection="column" gap={1.5}>
            <Box display="flex" gap={1} alignItems="center" flexWrap="wrap">
              <TextField
                size="small"
                label="LOL 根目录（包含 Game、Launcher、LeagueClient）"
                value={config.root}
                disabled={busy}
                sx={{ flex: '1 1 280px' }}
                onChange={(event) => {
                  const root = event.target.value.replace(/\//g, '\\');
                  setConfig({
                    root,
                    steps: config.steps.map((step) => ({
                      ...step,
                      executable: `${root.replace(/\\+$/, '')}\\Launcher\\Client.exe`,
                    })),
                  });
                }}
              />
              <Button
                size="small"
                variant="outlined"
                disabled={busy}
                onClick={() => {
                  void detectRoot();
                }}
              >
                读取运行中的登录器目录
              </Button>
            </Box>

            <Typography variant="caption" color="text.secondary" sx={{ lineHeight: 1.55 }}>
              {PRESET_HINT_TEXT}
            </Typography>

            <Box display="flex" flexDirection="column" gap={1}>
              {config.steps.map((step, index) => (
                <Box
                  key={index}
                  display="flex"
                  alignItems="center"
                  flexWrap="wrap"
                  gap={1}
                  sx={{
                    p: 1,
                    borderRadius: 1.5,
                    border: '1px solid var(--fa-border)',
                    backgroundColor: 'var(--fa-bg)',
                  }}
                >
                  <Typography variant="body2" sx={{ flex: '1 1 160px', fontSize: '0.78rem' }}>
                    {index + 1}. {step.label}
                  </Typography>
                  {(['x', 'y', 'delaySeconds'] as const).map((field) => (
                    <TextField
                      key={field}
                      size="small"
                      type="number"
                      label={field === 'delaySeconds' ? '等待(秒)' : field.toUpperCase()}
                      value={step[field]}
                      disabled={busy}
                      sx={{ width: field === 'delaySeconds' ? 88 : 78 }}
                      onChange={(event) => {
                        const value = Number(event.target.value);
                        setConfig((previous) => ({
                          ...previous,
                          steps: previous.steps.map((item, i) =>
                            i === index ? { ...item, [field]: value } : item,
                          ),
                        }));
                      }}
                    />
                  ))}
                  <Button
                    size="small"
                    variant="outlined"
                    disabled={busy || !config.root}
                    onClick={() => {
                      void record(index);
                    }}
                  >
                    {recording === index ? '记录中…' : '5 秒后录制'}
                  </Button>
                </Box>
              ))}
            </Box>
          </Box>
        </DialogContent>

        <DialogActions sx={{ justifyContent: 'space-between' }}>
          <Button
            size="small"
            disabled={busy}
            onClick={() =>
              setConfig({ ...config, steps: screenshotSteps(config.root) })
            }
          >
            恢复截图预设
          </Button>
          <Button size="small" variant="contained" onClick={() => setConfigOpen(false)}>
            完成
          </Button>
        </DialogActions>
      </Dialog>
    </>
  );
}
