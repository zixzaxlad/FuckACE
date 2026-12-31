import { Tooltip } from '@mui/material';
import type { ProcessStatus } from '../types/app';
import { PlaySolidIcon } from './Icons';

interface StatusBandProps {
  isAdmin: boolean;
  loading: boolean;
  isMonitoring: boolean;
  targetCores: number[];
  gameProcesses: string[];
  processStatus: ProcessStatus | null;
  onOpenAceInspection: () => void;
  onOpenGpuSpoof: () => void;
  onExecute: () => void;
}

interface MonitoredProcessItem {
  label: string;
  getRestricted: (status: ProcessStatus | null) => boolean;
}

const monitoredProcesses: MonitoredProcessItem[] = [
  {
    label: 'SGuard64',
    getRestricted: (status) => status?.sguard64_restricted ?? false,
  },
  {
    label: 'SGuardSvc64',
    getRestricted: (status) => status?.sguardsvc64_restricted ?? false,
  },
  {
    label: 'ACE-Tray',
    getRestricted: (status) => status?.ace_tray_restricted ?? false,
  },
  {
    label: 'ACE-Service64',
    getRestricted: (status) => status?.ace_service_restricted ?? false,
  },
];

function formatCoresShort(cores: number[]): string {
  if (cores.length === 0) return '检测中';
  if (cores.length <= 3) return `CORE ${cores.join(',')}`;
  return `CORE ${cores.slice(0, 3).join(',')} +${cores.length - 3}`;
}

export function StatusBand({
  isAdmin,
  loading,
  isMonitoring,
  targetCores,
  gameProcesses,
  processStatus,
  onOpenAceInspection,
  onOpenGpuSpoof,
  onExecute,
}: StatusBandProps) {
  const processStates = monitoredProcesses.map((item) => {
    const found = gameProcesses.some(
      (proc) => proc.toLowerCase() === item.label.toLowerCase(),
    );
    const restricted = found && item.getRestricted(processStatus);
    return { label: item.label, found, restricted };
  });

  const activeCount = processStates.filter((p) => p.found).length;
  const restrictedCount = processStates.filter((p) => p.restricted).length;
  const allRestricted = activeCount > 0 && restrictedCount === activeCount;

  const ledClass =
    activeCount === 0 ? '' : allRestricted ? 'ok' : 'warn';

  const headline =
    activeCount === 0
      ? '待命 · 未检测到 ACE 进程'
      : allRestricted
        ? `ACE 已受控 · ${restrictedCount} 个进程已限制`
        : restrictedCount > 0
          ? `部分受控 · ${restrictedCount}/${activeCount} 个进程已限制`
          : `检测到 ${activeCount} 个未限制的 ACE 进程`;

  const actionButton = (
    <button
      type="button"
      className="fa-btn fa-btn-solid"
      disabled={loading || isMonitoring || !isAdmin}
      onClick={onExecute}
    >
      <PlaySolidIcon />
      <span>{allRestricted ? '重新执行' : '执行限制'}</span>
    </button>
  );

  return (
    <section className="fa-status-band" aria-label="ACE 守护状态">
      <div className="fa-status-main">
        <div className="fa-status-head">
          <span className={`fa-led ${ledClass}`} />
          <span className="fa-status-title">{headline}</span>
          <span className="fa-status-meta">{formatCoresShort(targetCores)}</span>
        </div>

        <div className="fa-proc-ledger">
          {processStates.map((proc) => {
            const stateClass = !proc.found ? '' : proc.restricted ? 'ok' : 'warn';
            const stateTip = !proc.found
              ? `${proc.label}：未运行`
              : proc.restricted
                ? `${proc.label}：已限制`
                : `${proc.label}：运行中（未限制）`;

            return (
              <Tooltip key={proc.label} title={stateTip} arrow>
                <span className={`fa-proc-item ${proc.found ? '' : 'off'}`}>
                  <span className={`fa-proc-sq ${stateClass}`} />
                  <span>{proc.label}</span>
                </span>
              </Tooltip>
            );
          })}
        </div>
      </div>

      <div className="fa-status-actions">
        <button
          type="button"
          className="fa-btn fa-btn-outline fa-btn-sm"
          onClick={onOpenGpuSpoof}
        >
          显卡优化
        </button>
        <button
          type="button"
          className="fa-btn fa-btn-outline fa-btn-sm"
          onClick={onOpenAceInspection}
        >
          ACE 体检
        </button>

        {!isAdmin ? (
          <Tooltip title="需要以管理员身份运行才能执行进程限制" arrow>
            <span>{actionButton}</span>
          </Tooltip>
        ) : (
          actionButton
        )}
      </div>

      {(loading || isMonitoring) && <div className="fa-loading-bar" />}
    </section>
  );
}
