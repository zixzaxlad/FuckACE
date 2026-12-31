import { useEffect, useMemo, useRef } from 'react';
import { Slider, Tooltip } from '@mui/material';
import type { MemoryCleanStatus } from '../types/app';

interface MemoryCleanCardProps {
  status: MemoryCleanStatus | null;
  cleaning: boolean;
  autoMemoryCleanEnabled: boolean;
  autoMemoryCleanThreshold: number | null;
  onAutoMemoryCleanChange: (enabled: boolean) => void;
  onThresholdChange: (threshold: number | null) => void;
  onCleanNow: () => void;
}

const SEGMENT_COUNT = 24;

export function MemoryCleanCard({
  status,
  cleaning,
  autoMemoryCleanEnabled,
  autoMemoryCleanThreshold,
  onAutoMemoryCleanChange,
  onThresholdChange,
  onCleanNow,
}: MemoryCleanCardProps) {
  const lastThresholdRef = useRef(85);

  useEffect(() => {
    if (autoMemoryCleanThreshold !== null) {
      lastThresholdRef.current = autoMemoryCleanThreshold;
    }
  }, [autoMemoryCleanThreshold]);

  const memoryPercent = useMemo(() => {
    if (!status) return 0;
    return Math.min(100, Math.max(0, status.memory_percent));
  }, [status]);

  const usedGb = status?.used_memory_gb ?? 0;
  const totalGb = status?.total_memory_gb ?? 0;
  const litSegments = Math.round((memoryPercent / 100) * SEGMENT_COUNT);
  const toneClass =
    memoryPercent >= 85 ? 'danger' : memoryPercent >= 70 ? 'warn' : '';

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
      <div className="fa-sec-head" style={{ marginBottom: 0 }}>
        <span className="fa-sec-label">内存加速</span>
        <button
          type="button"
          className="fa-btn fa-btn-outline fa-btn-sm"
          disabled={cleaning}
          onClick={onCleanNow}
        >
          {cleaning ? '清理中...' : '立即清理'}
        </button>
      </div>

      <div className="fa-mem-readout">
        <div>
          <span className="fa-mem-num">{status ? memoryPercent.toFixed(0) : '--'}</span>
          <span className="fa-mem-unit">%</span>
        </div>
        <span className="fa-mem-gb">
          {status ? `${usedGb.toFixed(1)} / ${totalGb.toFixed(1)} GB` : '读取中...'}
        </span>
      </div>

      <div
        className="fa-seg-meter"
        role="progressbar"
        aria-label="系统内存占用"
        aria-valuenow={Math.round(memoryPercent)}
        aria-valuemin={0}
        aria-valuemax={100}
      >
        {Array.from({ length: SEGMENT_COUNT }, (_, idx) => (
          <span
            key={idx}
            className={`fa-seg-cell ${idx < litSegments ? `lit ${toneClass}` : ''}`}
          />
        ))}
      </div>

      <div className="fa-group" style={{ marginTop: 2 }}>
        <Tooltip title="检测到游戏启动时自动执行一次内存清理" placement="top" arrow>
          <div className="fa-row fa-row-compact">
            <span className="fa-row-title" style={{ fontSize: 12 }}>
              游戏启动前自动清理
            </span>
            <button
              type="button"
              role="switch"
              aria-checked={autoMemoryCleanEnabled}
              aria-label="游戏启动前自动清理"
              className="fa-switch"
              onClick={() => onAutoMemoryCleanChange(!autoMemoryCleanEnabled)}
            />
          </div>
        </Tooltip>

        <Tooltip title="内存占用达到设定阈值时自动清理，5 分钟内不重复触发" placement="top" arrow>
          <div className="fa-row fa-row-compact">
            <span className="fa-row-title" style={{ fontSize: 12 }}>
              超阈值自动清理
              {autoMemoryCleanThreshold !== null && (
                <span className="fa-status-meta">{autoMemoryCleanThreshold}%</span>
              )}
            </span>
            <button
              type="button"
              role="switch"
              aria-checked={autoMemoryCleanThreshold !== null}
              aria-label="超阈值自动清理"
              className="fa-switch"
              onClick={() =>
                onThresholdChange(
                  autoMemoryCleanThreshold !== null ? null : lastThresholdRef.current,
                )
              }
            />
          </div>
        </Tooltip>

        {autoMemoryCleanThreshold !== null && (
          <div className="fa-row fa-row-compact" style={{ paddingTop: 6, paddingBottom: 6 }}>
            <Slider
              size="small"
              value={autoMemoryCleanThreshold}
              min={50}
              max={95}
              step={5}
              marks
              valueLabelDisplay="off"
              aria-label="自动清理内存阈值"
              onChange={(_, value) => onThresholdChange(value as number)}
              sx={{ py: 0.5, my: 0, flex: 1 }}
            />
          </div>
        )}
      </div>
    </div>
  );
}
