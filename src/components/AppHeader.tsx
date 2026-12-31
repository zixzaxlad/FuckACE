import { Tooltip } from '@mui/material';
import {
  BellIcon,
  DownloadIcon,
  GitHubMarkIcon,
  MoonIcon,
  SunIcon,
} from './Icons';

export type AppTab = 'home' | 'games' | 'monitor' | 'logs';

interface AppHeaderProps {
  activeTab: AppTab;
  onTabChange: (tab: AppTab) => void;
  gameCount: number;
  appVersion: string;
  announcementCount: number;
  hasUpdate: boolean;
  darkMode: boolean;
  onOpenAnnouncements: () => void;
  onOpenUpdates: () => void;
  onOpenRepository: () => void | Promise<void>;
  onToggleTheme: () => void;
}

export function AppHeader({
  activeTab,
  onTabChange,
  gameCount,
  appVersion,
  announcementCount,
  hasUpdate,
  darkMode,
  onOpenAnnouncements,
  onOpenUpdates,
  onOpenRepository,
  onToggleTheme,
}: AppHeaderProps) {
  const tabs: Array<{ id: AppTab; label: string; count?: number }> = [
    { id: 'home', label: '概览' },
    { id: 'games', label: '游戏优化', count: gameCount },
    { id: 'monitor', label: '实时监控' },
    { id: 'logs', label: '日志' },
  ];

  return (
    <header className="fa-topbar">
      <div className="fa-brand">
        <img src="/logo.png" alt="FuckACE" className="fa-brand-logo" />
        <span className="fa-brand-name">FuckACE</span>
        <span className="fa-brand-ver">{appVersion}</span>
      </div>

      <nav className="fa-nav" role="tablist" aria-label="主导航">
        {tabs.map((tab) => (
          <button
            key={tab.id}
            type="button"
            role="tab"
            aria-selected={activeTab === tab.id}
            className="fa-nav-tab"
            onClick={() => onTabChange(tab.id)}
          >
            <span>{tab.label}</span>
            {tab.count !== undefined && (
              <span className="fa-tab-count">{tab.count}</span>
            )}
          </button>
        ))}
      </nav>

      <div className="fa-utils">
        <Tooltip title={announcementCount > 0 ? `公告（${announcementCount} 条未读）` : '公告'}>
          <button
            type="button"
            className="fa-icon-btn"
            aria-label="公告"
            onClick={onOpenAnnouncements}
          >
            <BellIcon />
            {announcementCount > 0 && <span className="fa-dot fa-dot-info" />}
          </button>
        </Tooltip>

        <Tooltip title={hasUpdate ? '发现新版本，点击查看更新' : '检查更新'}>
          <button
            type="button"
            className="fa-icon-btn"
            aria-label="检查更新"
            onClick={onOpenUpdates}
          >
            <DownloadIcon />
            {hasUpdate && <span className="fa-dot" />}
          </button>
        </Tooltip>

        <Tooltip title="GitHub 仓库（欢迎 Star）">
          <button
            type="button"
            className="fa-icon-btn"
            aria-label="GitHub 仓库"
            onClick={() => {
              void onOpenRepository();
            }}
          >
            <GitHubMarkIcon />
          </button>
        </Tooltip>

        <Tooltip title={darkMode ? '切换浅色外观' : '切换暗色外观'}>
          <button
            type="button"
            className="fa-icon-btn"
            aria-label={darkMode ? '切换浅色外观' : '切换暗色外观'}
            onClick={onToggleTheme}
          >
            {darkMode ? <SunIcon /> : <MoonIcon />}
          </button>
        </Tooltip>
      </div>
    </header>
  );
}
