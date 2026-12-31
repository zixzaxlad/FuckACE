import { useState } from 'react';
import { Tooltip } from '@mui/material';
import type {
  RestrictionSettingKey,
  RestrictionSettings,
} from '../types/app';
import { GameModeSwitch } from './GameModeSwitch';
import { ChevronDownIcon } from './Icons';

interface RestrictionControlCardProps {
  settings: RestrictionSettings;
  isAdmin: boolean;
  autoStartEnabled: boolean;
  isMonitoring: boolean;
  affinityCustomized: boolean;
  targetCores: number[];
  onSettingChange: (key: RestrictionSettingKey, checked: boolean) => void;
  onToggleAutoStartup: () => void;
  onOpenAffinitySettings: () => void;
}

function formatCoresLabel(cores: number[]): string {
  if (cores.length === 0) return '自动';
  if (cores.length <= 2) return `核心 ${cores.join(',')}`;
  return `${cores.length} 核`;
}

export function RestrictionControlCard({
  settings,
  isAdmin,
  autoStartEnabled,
  isMonitoring,
  affinityCustomized,
  targetCores,
  onSettingChange,
  onToggleAutoStartup,
  onOpenAffinitySettings,
}: RestrictionControlCardProps) {
  const [showAdvanced, setShowAdvanced] = useState(false);

  const activeAdvancedCount = [
    settings.enableEfficiencyMode,
    settings.enableIoPriority,
    settings.enableMemoryPriority,
  ].filter(Boolean).length;

  return (
    <div className="fa-col-left">
      <div>
        <div className="fa-sec-head">
          <span className="fa-sec-label">主动限制策略</span>
          <span className="fa-status-meta">开游戏后生效</span>
        </div>

        <div className="fa-group">
          <Tooltip
            title="将 ACE 进程绑定到指定核心（默认最后一颗，通常是能效小核），减少抢占性能核心"
            placement="top"
            arrow
          >
            <div className="fa-row">
              <div className="fa-row-text">
                <span className="fa-row-title">CPU 亲和性</span>
                <span className="fa-row-sub">绑定至能效核心，避免抢占游戏主核</span>
              </div>
              <div className="fa-row-right">
                <button
                  type="button"
                  className={`fa-mono-chip ${affinityCustomized ? 'customized' : ''}`}
                  disabled={isMonitoring}
                  onClick={onOpenAffinitySettings}
                  title="自定义 CPU 亲和性核心"
                >
                  {formatCoresLabel(targetCores)}
                </button>
                <button
                  type="button"
                  role="switch"
                  aria-checked={settings.enableCpuAffinity}
                  aria-label="CPU 亲和性"
                  className="fa-switch tone-ok"
                  disabled={isMonitoring}
                  onClick={() => onSettingChange('enableCpuAffinity', !settings.enableCpuAffinity)}
                />
              </div>
            </div>
          </Tooltip>

          <Tooltip
            title="降低 ACE 进程的 CPU 调度优先级，让游戏优先获得 CPU 时间"
            placement="top"
            arrow
          >
            <div className="fa-row">
              <div className="fa-row-text">
                <span className="fa-row-title">进程优先级</span>
                <span className="fa-row-sub">降低 ACE 的 CPU 调度权重</span>
              </div>
              <button
                type="button"
                role="switch"
                aria-checked={settings.enableProcessPriority}
                aria-label="进程优先级"
                className="fa-switch tone-ok"
                disabled={isMonitoring}
                onClick={() =>
                  onSettingChange('enableProcessPriority', !settings.enableProcessPriority)
                }
              />
            </div>
          </Tooltip>

          <GameModeSwitch />

          <button
            type="button"
            className="fa-disclosure"
            aria-expanded={showAdvanced}
            onClick={() => setShowAdvanced((open) => !open)}
          >
            <span>
              进阶与高风险项（效率 / I/O / 内存）
              {activeAdvancedCount > 0 && (
                <span className="fa-risk-tag" style={{ marginLeft: 6 }}>
                  · 已开 {activeAdvancedCount}
                </span>
              )}
            </span>
            <ChevronDownIcon
              style={{
                transform: showAdvanced ? 'rotate(180deg)' : 'rotate(0deg)',
                transition: 'transform 0.16s ease',
              }}
            />
          </button>

          {showAdvanced && (
            <div className="fa-disclosure-body">
              <Tooltip
                title="将 ACE 进程设为效率模式 (EcoQoS)，降低其运行频率和资源占用"
                placement="top"
                arrow
              >
                <div className="fa-row">
                  <div className="fa-row-text">
                    <span className="fa-row-title">效率模式 (EcoQoS)</span>
                    <span className="fa-row-sub">压低进程运行频率与能耗</span>
                  </div>
                  <button
                    type="button"
                    role="switch"
                    aria-checked={settings.enableEfficiencyMode}
                    aria-label="效率模式"
                    className="fa-switch tone-warn"
                    disabled={isMonitoring}
                    onClick={() =>
                      onSettingChange('enableEfficiencyMode', !settings.enableEfficiencyMode)
                    }
                  />
                </div>
              </Tooltip>

              <Tooltip
                title="降低 ACE 进程的磁盘读写优先级，减少与游戏抢 I/O（高风险，开启前需确认）"
                placement="top"
                arrow
              >
                <div className="fa-row">
                  <div className="fa-row-text">
                    <span className="fa-row-title">
                      I/O 优先级 <span className="fa-risk-tag">高风险</span>
                    </span>
                    <span className="fa-row-sub">降低磁盘读写优先级</span>
                  </div>
                  <button
                    type="button"
                    role="switch"
                    aria-checked={settings.enableIoPriority}
                    aria-label="I/O 优先级"
                    className="fa-switch tone-danger"
                    disabled={isMonitoring}
                    onClick={() => onSettingChange('enableIoPriority', !settings.enableIoPriority)}
                  />
                </div>
              </Tooltip>

              <Tooltip
                title="降低 ACE 进程的内存工作集优先级，减少内存占用影响（高风险，开启前需确认）"
                placement="top"
                arrow
              >
                <div className="fa-row">
                  <div className="fa-row-text">
                    <span className="fa-row-title">
                      内存优先级 <span className="fa-risk-tag">高风险</span>
                    </span>
                    <span className="fa-row-sub">降低内存工作集优先级</span>
                  </div>
                  <button
                    type="button"
                    role="switch"
                    aria-checked={settings.enableMemoryPriority}
                    aria-label="内存优先级"
                    className="fa-switch tone-danger"
                    disabled={isMonitoring}
                    onClick={() =>
                      onSettingChange('enableMemoryPriority', !settings.enableMemoryPriority)
                    }
                  />
                </div>
              </Tooltip>
            </div>
          )}
        </div>
      </div>

      <div>
        <div className="fa-sec-head">
          <span className="fa-sec-label">自动化守护</span>
        </div>

        <div className="fa-group">
          <Tooltip title="检测到游戏 ACE 进程时，自动执行一次主动限制" placement="top" arrow>
            <div className="fa-row">
              <div className="fa-row-text">
                <span className="fa-row-title">检测到 ACE 自动限制</span>
                <span className="fa-row-sub">游戏拉起新进程时自动接管</span>
              </div>
              <button
                type="button"
                role="switch"
                aria-checked={settings.autoRestrict}
                aria-label="检测到 ACE 自动限制"
                className="fa-switch"
                disabled={isMonitoring}
                onClick={() => onSettingChange('autoRestrict', !settings.autoRestrict)}
              />
            </div>
          </Tooltip>

          <Tooltip
            title="开机登录后自动在后台启动（约延迟 10 秒，驻留托盘不显示窗口）"
            placement="top"
            arrow
          >
            <div className="fa-row">
              <div className="fa-row-text">
                <span className="fa-row-title">开机静默自启动</span>
                <span className="fa-row-sub">登录后延迟驻留系统托盘</span>
              </div>
              <button
                type="button"
                role="switch"
                aria-checked={autoStartEnabled}
                aria-label="开机静默自启动"
                className="fa-switch"
                onClick={onToggleAutoStartup}
              />
            </div>
          </Tooltip>
        </div>

        {!isAdmin && (
          <div className="fa-row-sub" style={{ marginTop: 8, color: 'var(--fa-warn)' }}>
            当前未获取管理员权限，主动限制与注册表修改将受限。
          </div>
        )}
      </div>
    </div>
  );
}
