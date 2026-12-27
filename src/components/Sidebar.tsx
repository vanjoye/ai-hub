import React, { useMemo } from "react";
import {
  Archive,
  BookOpen,
  Clock,
  EyeOff,
  Globe,
  Home,
  Layers,
  PanelLeftClose,
  PanelLeftOpen,
  PlusCircle,
  Settings,
  Star,
} from "lucide-react";
import { useHubStore } from "../store/useHubStore";
import { NavKey } from "../types";
import { cn, PlatformAvatar } from "./ui";

export function Sidebar() {
  const {
    activeNav,
    setNav,
    platforms,
    accounts,
    sidebarCollapsed,
    toggleSidebar,
    hideEmptyPlatforms,
    setHideEmptyPlatforms,
  } = useHubStore();

  const activeAccounts = useMemo(
    () => accounts.filter((a) => !a.isArchived),
    [accounts]
  );

  const archivedCount = useMemo(
    () => accounts.filter((a) => a.isArchived).length,
    [accounts]
  );

  const favCount = useMemo(
    () => activeAccounts.filter((a) => a.isFavorite).length,
    [activeAccounts]
  );

  const countsByPlatform = useMemo(() => {
    const map: Record<string, number> = {};
    for (const a of activeAccounts) {
      map[a.platformId] = (map[a.platformId] ?? 0) + 1;
    }
    return map;
  }, [activeAccounts]);

  const visiblePlatforms = useMemo(() => {
    return platforms.filter((p) => {
      if (!p.enabled) return false;
      if (hideEmptyPlatforms && (countsByPlatform[p.platformId] ?? 0) === 0) {
        return false;
      }
      return true;
    });
  }, [platforms, hideEmptyPlatforms, countsByPlatform]);

  const navItem = (
    key: NavKey,
    icon: React.ReactNode,
    label: string,
    count?: number
  ) => {
    const isActive = activeNav === key;
    return (
      <button
        key={key}
        type="button"
        onClick={() => setNav(key)}
        title={sidebarCollapsed ? label : undefined}
        className={cn(
          "w-full flex items-center justify-between px-2.5 py-1.5 rounded-[8px] text-[13px] transition-colors duration-fx cursor-pointer border",
          isActive
            ? "bg-fx-card text-fx-tx font-semibold border-fx-border shadow-sm"
            : "bg-transparent text-fx-tx2 border-transparent hover:bg-fx-hover hover:text-fx-tx"
        )}
      >
        <span className="flex items-center gap-2.5 min-w-0">
          <span className="shrink-0">{icon}</span>
          {!sidebarCollapsed && <span className="truncate">{label}</span>}
        </span>
        {!sidebarCollapsed && typeof count === "number" && (
          <span className="text-[11px] font-mono px-1.5 py-0.2 rounded-full bg-fx-hover text-fx-tx2">
            {count}
          </span>
        )}
      </button>
    );
  };

  return (
    <aside
      className={cn(
        "h-screen bg-fx-bg2 border-r border-fx-border flex flex-col shrink-0 transition-all duration-fx",
        sidebarCollapsed ? "w-[64px]" : "w-[210px]"
      )}
    >
      {/* Top Brand */}
      <div className="h-14 px-3 flex items-center justify-between border-b border-fx-border shrink-0">
        <div className="flex items-center gap-2.5 min-w-0">
          <div className="w-8 h-8 rounded-[9px] bg-fx-primary text-[#FFFCF0] flex items-center justify-center font-bold text-xs shrink-0 shadow-sm">
            匣
          </div>
          {!sidebarCollapsed && (
            <div className="leading-tight min-w-0">
              <div className="font-bold text-[14px] text-fx-tx truncate">
                AI Hub · 智匣
              </div>
              <div className="text-[11px] text-fx-tx2 truncate">
                本地多账号工作台
              </div>
            </div>
          )}
        </div>
        <button
          type="button"
          onClick={() => void toggleSidebar()}
          title={sidebarCollapsed ? "展开导航栏" : "折叠导航栏"}
          className="p-1.5 rounded-[7px] text-fx-tx2 hover:bg-fx-hover hover:text-fx-tx cursor-pointer"
        >
          {sidebarCollapsed ? <PanelLeftOpen size={15} /> : <PanelLeftClose size={15} />}
        </button>
      </div>

      {/* Scrollable Navigation */}
      <div className="flex-1 overflow-y-auto px-2.5 py-3 space-y-4">
        <div className="space-y-0.5">
          {navItem("workbench", <Home size={15} />, "工作台")}
          {navItem("all", <Layers size={15} />, "全部账号", activeAccounts.length)}
          {navItem("favorites", <Star size={15} />, "收藏账号", favCount)}
          {navItem("recent", <Clock size={15} />, "最近使用")}
        </div>

        <div>
          {!sidebarCollapsed && (
            <div className="flex items-center justify-between px-2 mb-1.5">
              <span className="text-[11px] font-semibold text-fx-tx2 tracking-wide">
                AI 平台列表
              </span>
              <button
                type="button"
                onClick={() => void setHideEmptyPlatforms(!hideEmptyPlatforms)}
                title={hideEmptyPlatforms ? "显示全部已启用平台" : "隐藏无账号的平台"}
                className={cn(
                  "p-1 rounded hover:bg-fx-hover cursor-pointer",
                  hideEmptyPlatforms ? "text-fx-primary" : "text-fx-tx3"
                )}
              >
                <EyeOff size={12} />
              </button>
            </div>
          )}
          <div className="space-y-0.5">
            {visiblePlatforms.map((plat) =>
              navItem(
                `platform:${plat.platformId}`,
                <PlatformAvatar icon={plat.icon} color={plat.color} size="sm" />,
                plat.platformName,
                countsByPlatform[plat.platformId] ?? 0
              )
            )}
          </div>
        </div>
      </div>

      {/* Bottom Fixed Menu */}
      <div className="px-2.5 py-2.5 border-t border-fx-border space-y-0.5 shrink-0">
        {navItem("platforms", <PlusCircle size={15} />, "添加/管理平台")}
        {navItem("network", <Globe size={15} />, "网络管理")}
        {navItem("prompts", <BookOpen size={15} />, "提示词库")}
        {navItem("archived", <Archive size={15} />, "已归档", archivedCount)}
        {navItem("settings", <Settings size={15} />, "设置")}
      </div>
    </aside>
  );
}
