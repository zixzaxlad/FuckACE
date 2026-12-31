import { useMemo, useState } from 'react';
import { Tooltip } from '@mui/material';
import { SearchIcon } from './Icons';

interface PassiveActionItem {
  id: string;
  label: string;
  onClick: () => void;
}

interface PassiveActionsCardProps {
  loading: boolean;
  isAdmin: boolean;
  actions: PassiveActionItem[];
  onLowerAcePriority: () => void;
  onCheckRegistry: () => void;
  onResetRegistry: () => void;
}

export function PassiveActionsCard({
  loading,
  isAdmin,
  actions,
  onLowerAcePriority,
  onCheckRegistry,
  onResetRegistry,
}: PassiveActionsCardProps) {
  const [query, setQuery] = useState('');

  const filteredActions = useMemo(() => {
    const keyword = query.trim().toLowerCase();
    if (!keyword) return actions;
    return actions.filter(
      (item) =>
        item.label.toLowerCase().includes(keyword) ||
        item.id.toLowerCase().includes(keyword),
    );
  }, [actions, query]);

  return (
    <div className="fa-view-pad">
      <div className="fa-registry-head">
        <div>
          <div className="fa-status-title" style={{ fontSize: 14 }}>
            被动限制（注册表预设）
          </div>
          <div className="fa-row-sub" style={{ marginTop: 2 }}>
            开游戏前写入 IFEO 进程调度优先级，无需常驻即可生效
          </div>
        </div>

        <div style={{ display: 'flex', alignItems: 'center', gap: 8, flexWrap: 'wrap' }}>
          <button
            type="button"
            className="fa-btn fa-btn-outline fa-btn-sm"
            disabled={loading}
            onClick={onCheckRegistry}
          >
            检查状态
          </button>

          <button
            type="button"
            className="fa-btn fa-btn-outline fa-btn-sm"
            disabled={loading || !isAdmin}
            onClick={onResetRegistry}
          >
            恢复默认
          </button>

          <Tooltip
            title={
              !isAdmin
                ? '需要以管理员身份运行'
                : '将 ACE 相关进程写入低优先级注册表策略'
            }
            arrow
          >
            <span>
              <button
                type="button"
                className="fa-btn fa-btn-solid fa-btn-sm"
                disabled={loading || !isAdmin}
                onClick={onLowerAcePriority}
              >
                降低 ACE 优先级
              </button>
            </span>
          </Tooltip>
        </div>
      </div>

      <div className="fa-sec-head" style={{ marginBottom: 0 }}>
        <span className="fa-sec-label">
          单款游戏优化（{filteredActions.length} / {actions.length}）
        </span>

        <div className="fa-search-wrap">
          <span className="fa-search-icon">
            <SearchIcon />
          </span>
          <input
            type="search"
            className="fa-search-input"
            placeholder="搜索游戏..."
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            aria-label="搜索游戏优化"
          />
        </div>
      </div>

      {!isAdmin && (
        <div className="fa-row-sub" style={{ color: 'var(--fa-warn)' }}>
          当前未以管理员权限运行，写入注册表优化需要管理员权限。
        </div>
      )}

      {filteredActions.length === 0 ? (
        <div
          className="fa-row-sub"
          style={{
            padding: '28px 0',
            textAlign: 'center',
            fontSize: 12.5,
          }}
        >
          未找到匹配「{query}」的游戏优化项
        </div>
      ) : (
        <div className="fa-game-grid">
          {filteredActions.map((action) => {
            const cleanName = action.label.replace(/优化$/, '');
            return (
              <button
                key={action.id}
                type="button"
                className="fa-game-cell"
                disabled={loading || !isAdmin}
                onClick={action.onClick}
              >
                <span style={{ overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                  {cleanName}
                </span>
                <span className="fa-game-cell-act">优化</span>
              </button>
            );
          })}
        </div>
      )}
    </div>
  );
}
