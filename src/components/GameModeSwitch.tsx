import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { Tooltip } from '@mui/material';

export function GameModeSwitch() {
  const [enabled, setEnabled] = useState<boolean | null>(null);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState('');

  useEffect(() => {
    const refresh = async () => {
      try {
        setEnabled(await invoke<boolean>('get_game_mode'));
        setError('');
      } catch (failure) {
        setEnabled(null);
        setError(String(failure));
      }
    };

    const subscription = listen<boolean>('game-mode-changed', ({ payload }) => {
      setEnabled(payload);
      setError('');
    });
    void refresh();
    window.addEventListener('focus', refresh);
    return () => {
      window.removeEventListener('focus', refresh);
      void subscription.then((unlisten) => unlisten());
    };
  }, []);

  const change = async (checked: boolean) => {
    setSaving(true);
    try {
      setEnabled(await invoke<boolean>('set_game_mode', { enabled: checked }));
      setError('');
    } catch (failure) {
      setError(String(failure));
    } finally {
      setSaving(false);
    }
  };

  const isChecked = enabled === true;

  return (
    <Tooltip
      title={error || '修改 Windows 设置中的游戏模式。一键启动 LOL 时会自动开启。'}
      placement="top"
      arrow
    >
      <div className="fa-row">
        <div className="fa-row-text">
          <span
            className="fa-row-title"
            style={error ? { color: 'var(--fa-danger)' } : undefined}
          >
            Windows 游戏模式
          </span>
          <span className="fa-row-sub">与系统设置同步，启动 LOL 自动开启</span>
        </div>
        <button
          type="button"
          role="switch"
          aria-checked={isChecked}
          aria-label="Windows 游戏模式"
          className="fa-switch tone-ok"
          disabled={enabled === null || saving}
          onClick={() => {
            void change(!isChecked);
          }}
        />
      </div>
    </Tooltip>
  );
}
