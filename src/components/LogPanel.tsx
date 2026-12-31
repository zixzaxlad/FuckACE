import { useState, useLayoutEffect, useRef } from 'react';
import type { LogEntry } from '../types/app';

interface LogPanelProps {
  logs: LogEntry[];
  onClearLogs?: () => void;
}

const BOTTOM_THRESHOLD = 24;

export function LogPanel({ logs, onClearLogs }: LogPanelProps) {
  const containerRef = useRef<HTMLDivElement>(null);
  // 只有新日志到达前视图停留在底部时才自动跟随；用户上翻查看历史时不打断
  const stickToBottomRef = useRef(true);

  useLayoutEffect(() => {
    const container = containerRef.current;
    if (!container || !stickToBottomRef.current) {
      return;
    }

    container.scrollTop = container.scrollHeight;
  }, [logs]);

  const handleScroll = () => {
    const container = containerRef.current;
    if (!container) {
      return;
    }

    stickToBottomRef.current =
      container.scrollHeight - container.scrollTop - container.clientHeight < BOTTOM_THRESHOLD;
  };


  const [copied, setCopied] = useState(false);

  const handleCopy = () => {
    const text = logs.map((entry) => `[${entry.timestamp}] ${entry.message}`).join('\n');
    void navigator.clipboard?.writeText(text).then(() => {
      setCopied(true);
      setTimeout(() => setCopied(false), 1500);
    });
  };

  return (
    <div className="fa-view-pad" style={{ height: '100%' }}>
      <div className="fa-sec-head" style={{ marginBottom: 0 }}>
        <div>
          <div className="fa-status-title" style={{ fontSize: 14 }}>
            运行日志
          </div>
          <div className="fa-row-sub" style={{ marginTop: 2 }}>
            共 {logs.length} 条记录
          </div>
        </div>

        <div style={{ display: 'flex', gap: 8 }}>
          <button
            type="button"
            className="fa-btn fa-btn-outline fa-btn-sm"
            disabled={logs.length === 0}
            onClick={handleCopy}
          >
            {copied ? '已复制' : '复制全部'}
          </button>
          {onClearLogs && (
            <button
              type="button"
              className="fa-btn fa-btn-outline fa-btn-sm"
              disabled={logs.length === 0}
              onClick={onClearLogs}
            >
              清空
            </button>
          )}
        </div>
      </div>

      <div ref={containerRef} onScroll={handleScroll} className="fa-log-stream">
        {logs.length === 0 ? (
          <div style={{ color: 'var(--fa-ink-3)' }}>暂无日志记录</div>
        ) : (
          logs.map((log) => (
            <div key={log.id} className="fa-log-line">
              <span className="fa-log-ts">{log.timestamp}</span>
              <span>{log.message}</span>
            </div>
          ))
        )}
      </div>
    </div>
  );
}
