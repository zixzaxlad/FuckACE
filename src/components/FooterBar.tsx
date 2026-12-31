import { Tooltip } from '@mui/material';
import type { LogEntry, SystemInfo } from '../types/app';

interface FooterBarProps {
  latestLog: LogEntry | null;
  systemInfo: SystemInfo | null;
  onOpenLogs: () => void;
}

export function FooterBar({ latestLog, systemInfo, onOpenLogs }: FooterBarProps) {
  const hwTooltip = systemInfo
    ? `${systemInfo.cpu_model} · ${systemInfo.os_name} ${systemInfo.os_version.split('.')[0]} · ${systemInfo.webview2_env}`
    : '正在读取系统信息...';

  return (
    <footer className="fa-footer">
      <button
        type="button"
        className="fa-footer-log"
        onClick={onOpenLogs}
        title="点击查看完整运行日志"
      >
        <span style={{ color: 'var(--fa-ok)', flexShrink: 0 }}>●</span>
        <span className="fa-footer-log-text">
          {latestLog
            ? `${latestLog.timestamp} · ${latestLog.message}`
            : 'FuckACE 已就绪'}
        </span>
      </button>

      <Tooltip title={hwTooltip} placement="top-end" arrow>
        <div className="fa-footer-hw">
          {systemInfo ? (
            <>
              <span className={systemInfo.is_admin ? 'fa-admin-badge' : 'fa-nonadmin-badge'}>
                {systemInfo.is_admin ? '管理员' : '普通用户'}
              </span>
              <span>·</span>
              <span>
                {systemInfo.cpu_cores}C/{systemInfo.cpu_logical_cores}T
              </span>
              <span>·</span>
              <span>{systemInfo.total_memory_gb.toFixed(0)} GB</span>
            </>
          ) : (
            <span>读取硬件中...</span>
          )}
        </div>
      </Tooltip>
    </footer>
  );
}
