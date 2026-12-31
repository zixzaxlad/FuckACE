import { useMemo, useState } from 'react';
import { MetricChart, type MetricLine } from './MetricChart';
import type { OverlayPosition, PerfDataPoint } from '../types/app';

interface PerformancePanelProps {
  history: PerfDataPoint[];
  exportingReport: boolean;
  overlayEnabled: boolean;
  overlayPosition: OverlayPosition;
  onExportReport: () => void;
  onToggleOverlay: (enabled: boolean) => void;
  onChangeOverlayPosition: (position: OverlayPosition) => void;
}

type MetricFilter = 'all' | 'cpu' | 'mem' | 'io';

interface ChartSection {
  id: Exclude<MetricFilter, 'all'>;
  title: string;
  unit: string;
  tooltipFormatter: (value: unknown) => string;
  lines: readonly MetricLine[];
}

const chartLegendItems: ReadonlyArray<{ name: string; color: string }> = [
  { name: 'SGuard64', color: '#e05a54' },
  { name: 'SGuardSvc64', color: '#d89b3c' },
  { name: 'ACE-Tray', color: '#5294e2' },
  { name: 'ACE-Service64', color: '#9d7cd8' },
];

const chartSections: ChartSection[] = [
  {
    id: 'cpu',
    title: 'CPU 占用（占整机 %）',
    unit: '%',
    tooltipFormatter: (value: unknown) => `${value}%`,
    lines: [
      { dataKey: 'sguard_cpu', name: 'SGuard64', stroke: '#e05a54' },
      { dataKey: 'sguardsvc_cpu', name: 'SGuardSvc64', stroke: '#d89b3c' },
      { dataKey: 'acetray_cpu', name: 'ACE-Tray', stroke: '#5294e2' },
      { dataKey: 'aceservice_cpu', name: 'ACE-Service64', stroke: '#9d7cd8' },
    ],
  },
  {
    id: 'mem',
    title: '内存占用（MB）',
    unit: 'MB',
    tooltipFormatter: (value: unknown) => `${value} MB`,
    lines: [
      { dataKey: 'sguard_mem', name: 'SGuard64', stroke: '#e05a54' },
      { dataKey: 'sguardsvc_mem', name: 'SGuardSvc64', stroke: '#d89b3c' },
      { dataKey: 'acetray_mem', name: 'ACE-Tray', stroke: '#5294e2' },
      { dataKey: 'aceservice_mem', name: 'ACE-Service64', stroke: '#9d7cd8' },
    ],
  },
  {
    id: 'io',
    title: '磁盘 I/O（KB/s）',
    unit: 'KB',
    tooltipFormatter: (value: unknown) => `${value} KB/s`,
    lines: [
      { dataKey: 'sguard_io', name: 'SGuard64', stroke: '#e05a54' },
      { dataKey: 'sguardsvc_io', name: 'SGuardSvc64', stroke: '#d89b3c' },
      { dataKey: 'acetray_io', name: 'ACE-Tray', stroke: '#5294e2' },
      { dataKey: 'aceservice_io', name: 'ACE-Service64', stroke: '#9d7cd8' },
    ],
  },
];

function sumNullable(values: Array<number | null | undefined>): number {
  return values.reduce<number>((acc, val) => acc + (typeof val === 'number' ? val : 0), 0);
}

export function PerformancePanel({
  history,
  exportingReport,
  overlayEnabled,
  overlayPosition,
  onExportReport,
  onToggleOverlay,
  onChangeOverlayPosition,
}: PerformancePanelProps) {
  const nextPosition: OverlayPosition = overlayPosition === 'top-left' ? 'top-right' : 'top-left';
  const [filter, setFilter] = useState<MetricFilter>('all');

  const latestTotals = useMemo(() => {
    const latest = history[history.length - 1];
    if (!latest) return null;
    return {
      cpu: sumNullable([
        latest.sguard_cpu,
        latest.sguardsvc_cpu,
        latest.acetray_cpu,
        latest.aceservice_cpu,
      ]),
      mem: sumNullable([
        latest.sguard_mem,
        latest.sguardsvc_mem,
        latest.acetray_mem,
        latest.aceservice_mem,
      ]),
      io: sumNullable([
        latest.sguard_io,
        latest.sguardsvc_io,
        latest.acetray_io,
        latest.aceservice_io,
      ]),
    };
  }, [history]);

  const visibleSections =
    filter === 'all'
      ? chartSections
      : chartSections.filter((section) => section.id === filter);

  const chartHeight = filter === 'all' ? 88 : 220;

  return (
    <div className="fa-view-pad">
      <div className="fa-sec-head" style={{ marginBottom: 0 }}>
        <div>
          <div className="fa-status-title" style={{ fontSize: 14 }}>
            ACE 实时性能监控
          </div>
          <div className="fa-row-sub" style={{ marginTop: 2 }}>
            后台每 5 秒静默采样一次（已记录 {history.length} 个点）
          </div>
        </div>

        <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
          <div className="fa-seg-pills" role="group" aria-label="监控指标筛选">
            {(
              [
                ['all', '全部'],
                ['cpu', 'CPU'],
                ['mem', '内存'],
                ['io', 'I/O'],
              ] as const
            ).map(([id, label]) => (
              <button
                key={id}
                type="button"
                className={`fa-seg-pill ${filter === id ? 'active' : ''}`}
                onClick={() => setFilter(id)}
              >
                {label}
              </button>
            ))}
          </div>

          <button
            type="button"
            className="fa-btn fa-btn-outline fa-btn-sm"
            disabled={exportingReport || history.length === 0}
            onClick={onExportReport}
          >
            {exportingReport ? '生成中...' : '导出报告到桌面'}
          </button>
        </div>
      </div>

      <div className="fa-kpi-strip">
        <div className="fa-kpi-cell">
          <div className="fa-kpi-label">ACE 总 CPU</div>
          <div className="fa-kpi-val">
            {latestTotals ? `${latestTotals.cpu.toFixed(1)}%` : '--'}
          </div>
        </div>
        <div className="fa-kpi-cell">
          <div className="fa-kpi-label">ACE 总内存</div>
          <div className="fa-kpi-val">
            {latestTotals ? `${latestTotals.mem.toFixed(0)} MB` : '--'}
          </div>
        </div>
        <div className="fa-kpi-cell">
          <div className="fa-kpi-label">ACE 磁盘 I/O</div>
          <div className="fa-kpi-val">
            {latestTotals ? `${latestTotals.io.toFixed(1)} KB/s` : '--'}
          </div>
        </div>
      </div>

      <div className="fa-chart-box">
        <div
          style={{
            display: 'flex',
            justifyContent: 'flex-end',
            flexWrap: 'wrap',
            gap: 14,
            fontSize: 11,
            color: 'var(--fa-ink-2)',
          }}
          className="fa-mono"
        >
          <div style={{ display: 'flex', alignItems: 'center', gap: 8, marginRight: 'auto' }}>
            <span title="Alt+Shift+O 切换，无边框或窗口化游戏可见">悬浮窗</span>
            <button
              type="button"
              role="switch"
              aria-label="监控悬浮窗"
              aria-checked={overlayEnabled}
              className="fa-switch"
              onClick={() => onToggleOverlay(!overlayEnabled)}
            />
            <button
              type="button"
              className="fa-mono-chip"
              title="切换悬浮窗位置"
              onClick={() => onChangeOverlayPosition(nextPosition)}
            >
              {overlayPosition === 'top-left' ? '左上角' : '右上角'}
            </button>
          </div>
          {chartLegendItems.map((item) => (
            <span
              key={item.name}
              style={{ display: 'inline-flex', alignItems: 'center', gap: 5 }}
            >
              <span
                style={{
                  width: 10,
                  height: 2,
                  borderRadius: 1,
                  backgroundColor: item.color,
                  display: 'inline-block',
                }}
              />
              <span>{item.name}</span>
            </span>
          ))}
        </div>

        <div style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
          {visibleSections.map((section) => (
            <MetricChart
              key={section.id}
              title={section.title}
              data={history}
              unit={section.unit}
              height={chartHeight}
              tooltipFormatter={section.tooltipFormatter}
              lines={section.lines}
            />
          ))}
        </div>
      </div>
    </div>
  );
}
