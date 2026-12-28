import React, { useMemo, useState } from "react";
import {
  Archive,
  ArchiveRestore,
  Columns,
  Edit3,
  ExternalLink,
  Filter,
  FolderOpen,
  Globe,
  GripVertical,
  LayoutGrid,
  List,
  Monitor,
  MoreHorizontal,
  Pin,
  Play,
  Plus,
  Power,
  Search,
  Star,
  Trash2,
} from "lucide-react";
import { hubApi } from "../api";
import { useHubStore } from "../store/useHubStore";
import { AccountDto, IpTestResultDto, LaunchMode } from "../types";
import { LaunchModeBadge, SplitLaunchButton } from "./SplitLaunchButton";
import {
  Badge,
  Button,
  DropdownItem,
  DropdownMenu,
  Modal,
  PlatformAvatar,
} from "./ui";

export function AccountListView() {
  const {
    activeNav,
    platforms,
    accounts,
    runtimeMap,
    groups,
    tags,
    proxies,
    viewMode,
    setViewMode,
    openAddAccountModal,
    openEditAccountModal,
    loadBootstrap,
    refreshRuntimes,
    notify,
  } = useHubStore();

  const [search, setSearch] = useState("");
  const [filterOpen, setFilterOpen] = useState(false);
  const [platformFilter, setPlatformFilter] = useState("all");
  const [groupFilter, setGroupFilter] = useState("all");
  const [tagFilter, setTagFilter] = useState("all");
  const [statusFilter, setStatusFilter] = useState<"all" | "running" | "stopped">("all");

  const [selectedIds, setSelectedIds] = useState<string[]>([]);
  const [draggedId, setDraggedId] = useState<string | null>(null);

  // Quick Network Change Modal
  const [netModalAcc, setNetModalAcc] = useState<AccountDto | null>(null);
  const [quickNetMode, setQuickNetMode] = useState("system");
  const [quickProxyId, setQuickProxyId] = useState("");

  // Manual IP Check Modal
  const [ipCheckAcc, setIpCheckAcc] = useState<AccountDto | null>(null);
  const [ipCheckLoading, setIpCheckLoading] = useState(false);
  const [ipCheckResult, setIpCheckResult] = useState<IpTestResultDto | null>(null);
  const [ipCheckError, setIpCheckError] = useState<string | null>(null);

  // Safe Delete Confirmation Modal (default retains browser profile directory!)
  const [deleteTarget, setDeleteTarget] = useState<AccountDto | null>(null);
  const [permanentDeleteBrowserData, setPermanentDeleteBrowserData] = useState(false);

  // Set Default Launch Mode Quick Modal
  const [defaultModeAcc, setDefaultModeAcc] = useState<AccountDto | null>(null);
  const [defaultModeChoice, setDefaultModeChoice] = useState<LaunchMode>("browser_isolated");
  const [defaultCustomExe, setDefaultCustomExe] = useState("");

  const isArchivedView = activeNav === "archived";
  const navPlatformId = activeNav.startsWith("platform:")
    ? activeNav.replace("platform:", "")
    : null;

  const pageTitle = useMemo(() => {
    if (activeNav === "favorites") return "收藏账号";
    if (activeNav === "recent") return "最近使用";
    if (activeNav === "archived") return "已归档账号";
    if (navPlatformId) {
      return (
        platforms.find((p) => p.platformId === navPlatformId)?.platformName ??
        "平台账号"
      );
    }
    return "全部账号";
  }, [activeNav, navPlatformId, platforms]);

  const scopedAccounts = useMemo(() => {
    let base = accounts.filter((a) =>
      isArchivedView ? a.isArchived : !a.isArchived
    );
    if (activeNav === "favorites") {
      base = base.filter((a) => a.isFavorite);
    } else if (activeNav === "recent") {
      base = [...base]
        .filter((a) => Boolean(a.lastLaunchedAt))
        .sort((a, b) => b.lastLaunchedAt.localeCompare(a.lastLaunchedAt));
    } else if (navPlatformId) {
      base = base.filter((a) => a.platformId === navPlatformId);
    }

    const q = search.trim().toLowerCase();
    return base.filter((a) => {
      if (!navPlatformId && platformFilter !== "all" && a.platformId !== platformFilter) {
        return false;
      }
      if (groupFilter !== "all" && a.groupId !== groupFilter) return false;
      if (tagFilter !== "all" && !a.tags.some((t) => t.name === tagFilter)) {
        return false;
      }
      const running = Boolean(runtimeMap[a.id]?.isRunning);
      if (statusFilter === "running" && !running) return false;
      if (statusFilter === "stopped" && running) return false;

      if (!q) return true;
      return (
        a.nickname.toLowerCase().includes(q) ||
        a.platformName.toLowerCase().includes(q) ||
        a.notes.toLowerCase().includes(q) ||
        a.email.toLowerCase().includes(q) ||
        a.groupName.toLowerCase().includes(q) ||
        a.networkLabel.toLowerCase().includes(q) ||
        a.tags.some((t) => t.name.toLowerCase().includes(q))
      );
    });
  }, [
    accounts,
    isArchivedView,
    activeNav,
    navPlatformId,
    search,
    platformFilter,
    groupFilter,
    tagFilter,
    statusFilter,
    runtimeMap,
  ]);

  const runningInScope = useMemo(
    () => scopedAccounts.filter((a) => runtimeMap[a.id]?.isRunning).length,
    [scopedAccounts, runtimeMap]
  );

  const handleOpenOrSwitch = async (
    acc: AccountDto,
    forceNew = false,
    overrideMode?: "standard" | "app"
  ) => {
    try {
      const res = await hubApi.openAccountBrowser(acc.id, forceNew, overrideMode);
      notify(res.message, "success");
      await loadBootstrap();
      window.setTimeout(() => void refreshRuntimes(), 750);
    } catch (err) {
      notify(String(err), "error");
    }
  };

  const handleDefaultLaunch = async (acc: AccountDto) => {
    try {
      const res = await hubApi.launchAccountWithMode(acc.id);
      notify(res.message, "success");
      await loadBootstrap();
      window.setTimeout(() => void refreshRuntimes(), 750);
    } catch (err) {
      notify(String(err), "error");
    }
  };

  const handleTempLaunch = async (
    acc: AccountDto,
    tempMode: string,
    tempBrowser?: string
  ) => {
    try {
      if (tempMode === "custom_exe" && !acc.customExePath.trim()) {
        const picked = await hubApi.pickLocalExe(`选择用于临时启动「${acc.nickname}」的程序`);
        if (!picked) return;
        const res = await hubApi.testCustomExeLaunch(picked);
        notify(res.message, "success");
        return;
      }
      const res = await hubApi.launchAccountWithMode(acc.id, tempMode, tempBrowser);
      notify(res.message, "success");
      await loadBootstrap();
      window.setTimeout(() => void refreshRuntimes(), 750);
    } catch (err) {
      notify(String(err), "error");
    }
  };

  const openSetDefaultModeModal = (acc: AccountDto) => {
    setDefaultModeAcc(acc);
    setDefaultModeChoice((acc.launchMode as LaunchMode) || "browser_isolated");
    setDefaultCustomExe(acc.customExePath || "");
  };

  const handleSaveDefaultMode = async () => {
    if (!defaultModeAcc) return;
    try {
      await hubApi.setAccountDefaultLaunchMode(
        defaultModeAcc.id,
        defaultModeChoice,
        defaultModeChoice === "custom_exe" ? defaultCustomExe : undefined
      );
      setDefaultModeAcc(null);
      await loadBootstrap();
      notify("已更新账号默认启动方式", "success");
    } catch (err) {
      notify(String(err), "error");
    }
  };

  const handleCloseWindow = async (acc: AccountDto) => {
    try {
      const closed = await hubApi.closeAccountBrowser(acc.id);
      await refreshRuntimes();
      notify(
        closed
          ? `已正常关闭「${acc.nickname}」浏览器窗口`
          : `「${acc.nickname}」当前未打开窗口`,
        "info"
      );
    } catch (err) {
      notify(String(err), "error");
    }
  };

  const handleToggleFav = async (acc: AccountDto) => {
    await hubApi.toggleFavorite(acc.id, !acc.isFavorite);
    await loadBootstrap();
    notify(acc.isFavorite ? "已取消收藏" : "已加入收藏账号", "info");
  };

  const handleTogglePin = async (acc: AccountDto) => {
    await hubApi.togglePinned(acc.id, !acc.isPinned);
    await loadBootstrap();
    notify(acc.isPinned ? "已取消首页固定" : "已固定到工作台首页", "info");
  };

  const handleArchive = async (ids: string[], archived: boolean) => {
    try {
      await hubApi.setArchiveState(ids, archived);
      setSelectedIds([]);
      await loadBootstrap();
      notify(
        archived ? `已归档 ${ids.length} 个账号` : `已恢复 ${ids.length} 个账号`,
        "success"
      );
    } catch (err) {
      notify(String(err), "error");
    }
  };

  const handleTriggerIpCheck = async (acc: AccountDto) => {
    setIpCheckAcc(acc);
    setIpCheckLoading(true);
    setIpCheckResult(null);
    setIpCheckError(null);
    try {
      const res = await hubApi.testAccountIp(acc.id);
      setIpCheckResult(res);
      await loadBootstrap();
    } catch (err) {
      setIpCheckError(String(err));
    } finally {
      setIpCheckLoading(false);
    }
  };

  const handleSaveQuickNetwork = async () => {
    if (!netModalAcc) return;
    try {
      const [, isRunning] = await hubApi.changeAccountNetwork(
        netModalAcc.id,
        quickNetMode,
        quickProxyId
      );
      setNetModalAcc(null);
      await loadBootstrap();
      if (isRunning) {
        notify(
          "代理配置已更新。该账号窗口正在运行中，请关闭并重新打开该账号环境以使新网络生效！",
          "warning"
        );
      } else {
        notify("账号独立网络配置已更新", "success");
      }
    } catch (err) {
      notify(String(err), "error");
    }
  };

  const handleConfirmDelete = async () => {
    if (!deleteTarget) return;
    try {
      await hubApi.removeAccount(deleteTarget.id, permanentDeleteBrowserData);
      setSelectedIds((s) => s.filter((id) => id !== deleteTarget.id));
      const deletedMsg = permanentDeleteBrowserData
        ? `已删除「${deleteTarget.nickname}」管理记录及对应独立浏览器目录`
        : `已删除「${deleteTarget.nickname}」管理记录（已按默认策略保留独立浏览器数据目录）`;
      setDeleteTarget(null);
      setPermanentDeleteBrowserData(false);
      await loadBootstrap();
      notify(deletedMsg, "info");
    } catch (err) {
      notify(String(err), "error");
    }
  };

  const handleShortcut = async (acc: AccountDto) => {
    try {
      const path = await hubApi.createDesktopShortcut(acc.id);
      notify(`已在桌面生成快捷方式: ${path}`, "success");
    } catch (err) {
      notify(String(err), "error");
    }
  };

  const handleDropSort = async (targetId: string) => {
    if (!draggedId || draggedId === targetId) return;
    const ids = scopedAccounts.map((a) => a.id);
    const fromIdx = ids.indexOf(draggedId);
    const toIdx = ids.indexOf(targetId);
    if (fromIdx < 0 || toIdx < 0) return;

    const reordered = [...ids];
    const [moved] = reordered.splice(fromIdx, 1);
    reordered.splice(toIdx, 0, moved);
    setDraggedId(null);

    try {
      await hubApi.reorderAccounts(reordered);
      await loadBootstrap();
    } catch (err) {
      notify(String(err), "error");
    }
  };

  const handleTileSelected = async () => {
    const ids =
      selectedIds.length >= 2
        ? selectedIds
        : scopedAccounts.filter((a) => runtimeMap[a.id]?.isRunning).map((a) => a.id);
    if (ids.length < 2) {
      notify("请先勾选至少 2 个账号（或确保有至少 2 个正在运行的窗口）以并排查看", "warning");
      return;
    }
    try {
      for (const id of ids) {
        if (!runtimeMap[id]?.isRunning) {
          await hubApi.openAccountBrowser(id, false);
        }
      }
      await new Promise((r) => window.setTimeout(r, 1200));
      const cnt = await hubApi.tileWindows(ids, "columns");
      await refreshRuntimes();
      notify(`已将 ${cnt} 个独立浏览器窗口自动并排分屏`, "success");
    } catch (err) {
      notify(String(err), "error");
    }
  };

  const renderExpireInfo = (acc: AccountDto) => {
    const d = acc.subscription.daysRemaining;
    if (!acc.subscription.expireDate) {
      return <span className="text-fx-tx3">—</span>;
    }
    if (d !== null && d < 0) {
      return <Badge tone="danger">已过期</Badge>;
    }
    if (d === 0) {
      return <Badge tone="danger">今日到期</Badge>;
    }
    if (d !== null && d <= 3) {
      return <Badge tone="danger">剩 {d} 天</Badge>;
    }
    if (d !== null && d <= 7) {
      return <Badge tone="warning">剩 {d} 天</Badge>;
    }
    return <span className="font-mono text-xs text-fx-tx2">{acc.subscription.expireDate}</span>;
  };

  const renderMoreMenu = (acc: AccountDto, running: boolean) => (
    <DropdownMenu
      trigger={(toggle) => (
        <Button variant="ghost" size="icon" onClick={toggle} title="更多操作">
          <MoreHorizontal size={15} />
        </Button>
      )}
    >
      {(close) => (
        <>
          <DropdownItem
            onClick={() => {
              close();
              openEditAccountModal(acc);
            }}
          >
            <Edit3 size={13} /> 编辑账号与订阅到期
          </DropdownItem>
          <DropdownItem
            onClick={() => {
              close();
              void handleToggleFav(acc);
            }}
          >
            <Star size={13} /> {acc.isFavorite ? "取消收藏" : "收藏账号"}
          </DropdownItem>
          <DropdownItem
            onClick={() => {
              close();
              void handleTogglePin(acc);
            }}
          >
            <Pin size={13} /> {acc.isPinned ? "取消首页固定" : "固定到工作台"}
          </DropdownItem>
          <DropdownItem
            onClick={() => {
              close();
              setQuickNetMode(acc.networkMode);
              setQuickProxyId(acc.proxyConfigId);
              setNetModalAcc(acc);
            }}
          >
            <Globe size={13} /> 修改网络配置
          </DropdownItem>
          <DropdownItem
            onClick={() => {
              close();
              void handleTriggerIpCheck(acc);
            }}
          >
            <Globe size={13} /> 手动检测出口 IP
          </DropdownItem>
          <div className="my-1 border-t border-fx-border" />
          <DropdownItem
            onClick={() => {
              close();
              void handleOpenOrSwitch(acc, true, "standard");
            }}
          >
            <Play size={13} /> 新开普通浏览器窗口
          </DropdownItem>
          <DropdownItem
            onClick={() => {
              close();
              void handleOpenOrSwitch(acc, true, "app");
            }}
          >
            <Monitor size={13} /> 以 App 应用窗口打开
          </DropdownItem>
          <DropdownItem
            disabled={!running}
            onClick={() => {
              close();
              void handleOpenOrSwitch(acc, false);
            }}
          >
            <ExternalLink size={13} /> 切换至已打开窗口
          </DropdownItem>
          <DropdownItem
            onClick={() => {
              close();
              void hubApi.openAccountProfileDir(acc.id);
            }}
          >
            <FolderOpen size={13} /> 查看独立数据目录
          </DropdownItem>
          <DropdownItem
            onClick={() => {
              close();
              void handleShortcut(acc);
            }}
          >
            <Monitor size={13} /> 创建桌面快捷方式
          </DropdownItem>
          <DropdownItem
            disabled={!running}
            onClick={() => {
              close();
              void handleCloseWindow(acc);
            }}
          >
            <Power size={13} /> 关闭该账号窗口
          </DropdownItem>
          <div className="my-1 border-t border-fx-border" />
          <DropdownItem
            onClick={() => {
              close();
              void handleArchive([acc.id], !acc.isArchived);
            }}
          >
            {acc.isArchived ? (
              <>
                <ArchiveRestore size={13} /> 恢复此账号
              </>
            ) : (
              <>
                <Archive size={13} /> 归档账号
              </>
            )}
          </DropdownItem>
          <DropdownItem
            danger
            onClick={() => {
              close();
              setDeleteTarget(acc);
              setPermanentDeleteBrowserData(false);
            }}
          >
            <Trash2 size={13} /> 删除账号...
          </DropdownItem>
        </>
      )}
    </DropdownMenu>
  );

  return (
    <div className="flex-1 flex flex-col h-screen overflow-hidden fx-page-enter">
      {/* Main Content Top Bar (Section 4) */}
      <header className="px-6 py-3 border-b border-fx-border bg-fx-bg flex items-center justify-between gap-3 flex-wrap shrink-0">
        <div className="flex items-center gap-3">
          <h1 className="text-[17px] font-bold text-fx-tx">{pageTitle}</h1>
          <Badge tone="neutral">共 {scopedAccounts.length} 个</Badge>
          <Badge tone={runningInScope > 0 ? "success" : "neutral"}>
            运行中 {runningInScope}
          </Badge>
        </div>

        <div className="flex items-center gap-2 flex-wrap">
          <div className="relative w-56">
            <Search
              size={14}
              className="absolute left-2.5 top-1/2 -translate-y-1/2 text-fx-tx3 pointer-events-none"
            />
            <input
              type="text"
              placeholder="模糊搜索昵称、标签、网络..."
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              className="w-full h-8 pl-8 pr-2.5 rounded-[8px] bg-fx-bg2 border border-fx-border2 text-xs focus:outline-none focus:border-fx-primary"
            />
          </div>

          <Button
            variant={filterOpen ? "accent" : "secondary"}
            size="sm"
            onClick={() => setFilterOpen((o) => !o)}
          >
            <Filter size={13} />
            筛选
          </Button>

          <Button
            variant="secondary"
            size="sm"
            onClick={() => void handleTileSelected()}
            title="将勾选或正在运行的多个账号窗口左右分屏并排"
          >
            <Columns size={13} />
            并排窗口
          </Button>

          <div className="inline-flex rounded-[8px] border border-fx-border2 bg-fx-bg2 p-0.5">
            <button
              type="button"
              onClick={() => void setViewMode("list")}
              title="圆角列表视图"
              className={`px-2 py-1 rounded-[6px] cursor-pointer ${
                viewMode === "list"
                  ? "bg-fx-card text-fx-tx shadow-sm"
                  : "text-fx-tx2"
              }`}
            >
              <List size={13} />
            </button>
            <button
              type="button"
              onClick={() => void setViewMode("card")}
              title="网格卡片视图"
              className={`px-2 py-1 rounded-[6px] cursor-pointer ${
                viewMode === "card"
                  ? "bg-fx-card text-fx-tx shadow-sm"
                  : "text-fx-tx2"
              }`}
            >
              <LayoutGrid size={13} />
            </button>
          </div>

          {!isArchivedView && (
            <Button
              variant="primary"
              size="md"
              onClick={() => openAddAccountModal(navPlatformId ?? undefined)}
            >
              <Plus size={15} />
              添加账号
            </Button>
          )}
        </div>
      </header>

      {/* Expandable Multi-Filter Bar */}
      {filterOpen && (
        <div className="px-6 py-2.5 bg-fx-bg2 border-b border-fx-border flex items-center gap-3 flex-wrap text-xs">
          {!navPlatformId && (
            <label className="flex items-center gap-1.5">
              <span className="text-fx-tx2">平台:</span>
              <select
                value={platformFilter}
                onChange={(e) => setPlatformFilter(e.target.value)}
                className="h-7 px-2 rounded bg-fx-card border border-fx-border2"
              >
                <option value="all">全部平台</option>
                {platforms.map((p) => (
                  <option key={p.platformId} value={p.platformId}>
                    {p.platformName}
                  </option>
                ))}
              </select>
            </label>
          )}

          <label className="flex items-center gap-1.5">
            <span className="text-fx-tx2">分组:</span>
            <select
              value={groupFilter}
              onChange={(e) => setGroupFilter(e.target.value)}
              className="h-7 px-2 rounded bg-fx-card border border-fx-border2"
            >
              <option value="all">全部分组</option>
              {groups.map((g) => (
                <option key={g.id} value={g.id}>
                  {g.name}
                </option>
              ))}
            </select>
          </label>

          <label className="flex items-center gap-1.5">
            <span className="text-fx-tx2">标签:</span>
            <select
              value={tagFilter}
              onChange={(e) => setTagFilter(e.target.value)}
              className="h-7 px-2 rounded bg-fx-card border border-fx-border2"
            >
              <option value="all">全部标签</option>
              {tags.map((t) => (
                <option key={t.id} value={t.name}>
                  {t.name}
                </option>
              ))}
            </select>
          </label>

          <label className="flex items-center gap-1.5">
            <span className="text-fx-tx2">运行状态:</span>
            <select
              value={statusFilter}
              onChange={(e) =>
                setStatusFilter(e.target.value as "all" | "running" | "stopped")
              }
              className="h-7 px-2 rounded bg-fx-card border border-fx-border2"
            >
              <option value="all">全部</option>
              <option value="running">仅运行中</option>
              <option value="stopped">仅未打开</option>
            </select>
          </label>

          <Button
            variant="ghost"
            size="sm"
            onClick={() => {
              setPlatformFilter("all");
              setGroupFilter("all");
              setTagFilter("all");
              setStatusFilter("all");
              setSearch("");
            }}
          >
            重置筛选
          </Button>
        </div>
      )}

      {/* Batch Action Bar */}
      {selectedIds.length > 0 && (
        <div className="mx-6 mt-3 px-4 py-2 rounded-[10px] bg-fx-bg2 border border-fx-primary/40 flex items-center justify-between text-xs">
          <span>已选择 {selectedIds.length} 个账号</span>
          <div className="flex items-center gap-2">
            <Button
              variant="secondary"
              size="sm"
              onClick={() => void handleArchive(selectedIds, !isArchivedView)}
            >
              {isArchivedView ? <ArchiveRestore size={12} /> : <Archive size={12} />}
              {isArchivedView ? "批量恢复" : "批量归档"}
            </Button>
            <Button variant="ghost" size="sm" onClick={() => setSelectedIds([])}>
              取消选择
            </Button>
          </div>
        </div>
      )}

      {/* Main List / Card Scroll Region */}
      <div className="flex-1 overflow-y-auto p-6">
        {scopedAccounts.length === 0 ? (
          <div className="p-10 rounded-[13px] bg-fx-bg2 border border-dashed border-fx-border2 text-center space-y-3 max-w-lg mx-auto mt-6">
            <div className="text-[15px] font-semibold text-fx-tx">
              暂无匹配的 AI 账号记录
            </div>
            <p className="text-xs text-fx-tx2">
              你可以点击右上角「添加账号」创建独立隔离的浏览器环境，拖拽行可自由调整排序。
            </p>
          </div>
        ) : viewMode === "list" ? (
          /* Rounded List Cards (Matches user's Section 1.2 & Section 6 layout!) */
          <div className="space-y-2.5">
            {scopedAccounts.map((acc) => {
              const running = Boolean(runtimeMap[acc.id]?.isRunning);
              const checked = selectedIds.includes(acc.id);
              return (
                <div
                  key={acc.id}
                  draggable
                  onDragStart={() => setDraggedId(acc.id)}
                  onDragOver={(e) => e.preventDefault()}
                  onDrop={() => void handleDropSort(acc.id)}
                  className="px-4 py-3 rounded-[11px] bg-fx-card border border-fx-border hover:border-fx-border2 shadow-sm flex items-center justify-between gap-3 transition-colors"
                >
                  <div className="flex items-center gap-3 min-w-0 flex-1">
                    <span
                      className="text-fx-tx3 cursor-grab active:cursor-grabbing"
                      title="拖拽调整排序"
                    >
                      <GripVertical size={14} />
                    </span>
                    <input
                      type="checkbox"
                      checked={checked}
                      onChange={() =>
                        setSelectedIds((prev) =>
                          prev.includes(acc.id)
                            ? prev.filter((x) => x !== acc.id)
                            : [...prev, acc.id]
                        )
                      }
                      className="accent-[var(--fx-primary)] w-3.5 h-3.5 shrink-0 cursor-pointer"
                    />
                    <PlatformAvatar
                      icon={acc.platformIcon}
                      color={acc.platformColor}
                    />
                    <div className="min-w-0 flex-1">
                      <div className="flex items-center gap-2 flex-wrap">
                        <span className="font-semibold text-[14px] text-fx-tx truncate">
                          {acc.nickname}
                        </span>
                        <span className="text-xs text-fx-tx2">
                          {acc.platformName}
                        </span>
                        {acc.isFavorite && (
                          <Star
                            size={12}
                            className="text-fx-warning fill-current"
                          />
                        )}
                        <Badge tone="primary">{acc.subscription.planType}</Badge>
                        <LaunchModeBadge acc={acc} />
                        {acc.groupName && (
                          <Badge tone="neutral">{acc.groupName}</Badge>
                        )}
                        {acc.tags.map((t) => (
                          <Badge key={t.id} tone="purple">
                            #{t.name}
                          </Badge>
                        ))}
                      </div>
                      <div className="text-[11.5px] text-fx-tx2 mt-0.5 flex items-center gap-3 flex-wrap">
                        <span>
                          浏览器: {acc.browser === "chrome" ? "Chrome" : "Edge"}
                          {acc.windowMode === "app" ? " (App)" : ""}
                        </span>
                        <span>
                          最后使用:{" "}
                          <span className="font-mono">
                            {acc.lastLaunchedAt
                              ? acc.lastLaunchedAt.slice(0, 16)
                              : "尚未使用"}
                          </span>
                        </span>
                        {acc.notes && <span className="truncate">备注: {acc.notes}</span>}
                      </div>
                    </div>
                  </div>

                  {/* Right Structured Columns: Network / Remaining Quota / Expire / Status / Actions */}
                  <div className="flex items-center gap-4 shrink-0">
                    <div className="w-28 text-xs">
                      <div className="text-[11px] text-fx-tx3">网络</div>
                      <div className="font-medium text-fx-tx truncate flex items-center gap-1">
                        <span>{acc.networkLabel}</span>
                      </div>
                      {acc.proxyAuthUnsupported && (
                        <span className="text-[10px] text-fx-warning">
                          认证暂不支持
                        </span>
                      )}
                    </div>

                    <div className="w-28 text-xs hidden md:block">
                      <div className="text-[11px] text-fx-tx3">剩余额度</div>
                      <div className="text-fx-tx2 truncate" title={acc.usage.displayText}>
                        {acc.usage.displayText}
                      </div>
                    </div>

                    <div className="w-24 text-xs hidden xl:block">
                      <div className="text-[11px] text-fx-tx3">到期时间</div>
                      <div>{renderExpireInfo(acc)}</div>
                    </div>

                    <div className="w-24">
                      {running ? (
                        <Badge tone="success">
                          <span className="w-1.5 h-1.5 rounded-full bg-fx-success" />
                          运行中
                        </Badge>
                      ) : (
                        <Badge tone="neutral">
                          <span className="w-1.5 h-1.5 rounded-full bg-fx-border2" />
                          未打开
                        </Badge>
                      )}
                    </div>

                    <div className="flex items-center gap-1.5">
                      <SplitLaunchButton
                        acc={acc}
                        isRunning={running}
                        onDefaultLaunch={(a) => void handleDefaultLaunch(a)}
                        onTempLaunch={(a, m, b) => void handleTempLaunch(a, m, b)}
                        onOpenDefaultSettings={openSetDefaultModeModal}
                      />
                      {renderMoreMenu(acc, running)}
                    </div>
                  </div>
                </div>
              );
            })}
          </div>
        ) : (
          /* Grid Card View */
          <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-4">
            {scopedAccounts.map((acc) => {
              const running = Boolean(runtimeMap[acc.id]?.isRunning);
              return (
                <div
                  key={acc.id}
                  draggable
                  onDragStart={() => setDraggedId(acc.id)}
                  onDragOver={(e) => e.preventDefault()}
                  onDrop={() => void handleDropSort(acc.id)}
                  className="p-4 rounded-[12px] bg-fx-card border border-fx-border hover:border-fx-border2 shadow-sm flex flex-col gap-3"
                >
                  <div className="flex items-start justify-between gap-2">
                    <div className="flex items-center gap-2.5 min-w-0">
                      <PlatformAvatar
                        icon={acc.platformIcon}
                        color={acc.platformColor}
                      />
                      <div className="min-w-0">
                        <div className="font-semibold text-[14.5px] truncate flex items-center gap-1.5">
                          <span>{acc.nickname}</span>
                          {acc.isFavorite && (
                            <Star
                              size={12}
                              className="text-fx-warning fill-current shrink-0"
                            />
                          )}
                        </div>
                        <div className="text-xs text-fx-tx2 flex items-center gap-1.5 flex-wrap mt-0.5">
                          <span>
                            {acc.platformName} · {acc.subscription.planType}
                          </span>
                          <LaunchModeBadge acc={acc} />
                        </div>
                      </div>
                    </div>
                    {running ? (
                      <Badge tone="success">运行中</Badge>
                    ) : (
                      <Badge tone="neutral">未打开</Badge>
                    )}
                  </div>

                  <div className="p-2.5 rounded-[9px] bg-fx-bg2 border border-fx-border space-y-1.5 text-xs">
                    <div className="flex justify-between">
                      <span className="text-fx-tx2">独立网络</span>
                      <span className="font-medium">{acc.networkLabel}</span>
                    </div>
                    <div className="flex justify-between">
                      <span className="text-fx-tx2">剩余额度</span>
                      <span>{acc.usage.displayText}</span>
                    </div>
                    <div className="flex justify-between items-center">
                      <span className="text-fx-tx2">订阅到期</span>
                      {renderExpireInfo(acc)}
                    </div>
                    <div className="flex justify-between">
                      <span className="text-fx-tx2">最后使用</span>
                      <span className="font-mono text-[11px]">
                        {acc.lastLaunchedAt ? acc.lastLaunchedAt.slice(0, 16) : "—"}
                      </span>
                    </div>
                  </div>

                  <div className="flex items-center justify-between pt-1 mt-auto">
                    <div className="flex items-center gap-1.5">
                      <SplitLaunchButton
                        acc={acc}
                        isRunning={running}
                        onDefaultLaunch={(a) => void handleDefaultLaunch(a)}
                        onTempLaunch={(a, m, b) => void handleTempLaunch(a, m, b)}
                        onOpenDefaultSettings={openSetDefaultModeModal}
                      />
                      {running && (
                        <Button
                          variant="secondary"
                          size="sm"
                          onClick={() => void handleCloseWindow(acc)}
                        >
                          关闭
                        </Button>
                      )}
                    </div>
                    {renderMoreMenu(acc, running)}
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </div>

      {/* Quick Modify Network Modal */}
      <Modal
        open={Boolean(netModalAcc)}
        onClose={() => setNetModalAcc(null)}
        title={`修改网络 · ${netModalAcc?.nickname ?? ""}`}
        maxWidth="max-w-md"
      >
        <div className="p-5 space-y-3.5">
          <div>
            <label className="block text-xs font-semibold text-fx-tx2 mb-1">
              网络模式
            </label>
            <select
              className="w-full h-8.5 px-2.5 rounded-[8px] bg-fx-bg2 border border-fx-border2 text-xs"
              value={quickNetMode}
              onChange={(e) => setQuickNetMode(e.target.value)}
            >
              <option value="system">系统默认网络</option>
              <option value="direct">直连</option>
              <option value="proxy">绑定独立代理节点</option>
            </select>
          </div>
          {quickNetMode === "proxy" && (
            <div>
              <label className="block text-xs font-semibold text-fx-tx2 mb-1">
                选择代理配置
              </label>
              <select
                className="w-full h-8.5 px-2.5 rounded-[8px] bg-fx-bg2 border border-fx-border2 text-xs"
                value={quickProxyId}
                onChange={(e) => setQuickProxyId(e.target.value)}
              >
                <option value="">请选择...</option>
                {proxies.map((p) => (
                  <option key={p.id} value={p.id}>
                    {p.name} ({p.proxyType.toUpperCase()} {p.host}:{p.port})
                  </option>
                ))}
              </select>
            </div>
          )}
          <p className="text-xs text-fx-tx2">
            提示：不会修改 Windows 全局代理设置。若该账号浏览器已打开，切换代理后需要重新启动该账号窗口才能生效。
          </p>
        </div>
        <div className="px-5 py-3 bg-fx-bg2 border-t border-fx-border flex justify-end gap-2">
          <Button variant="secondary" onClick={() => setNetModalAcc(null)}>
            取消
          </Button>
          <Button variant="primary" onClick={() => void handleSaveQuickNetwork()}>
            保存网络设置
          </Button>
        </div>
      </Modal>

      {/* Manual IP Check Result Modal */}
      <Modal
        open={Boolean(ipCheckAcc)}
        onClose={() => setIpCheckAcc(null)}
        title={`手动网络与出口 IP 检测 · ${ipCheckAcc?.nickname ?? ""}`}
        maxWidth="max-w-lg"
      >
        <div className="p-5 space-y-3 text-xs">
          {ipCheckLoading && (
            <div className="py-6 text-center text-fx-tx2">
              正在通过该账号配置的独立网络通道请求检测服务，请稍候...
            </div>
          )}
          {ipCheckError && (
            <div className="p-3.5 rounded-[9px] bg-fx-danger/15 border border-fx-danger/30 text-fx-danger space-y-1">
              <div className="font-semibold">检测未通过（未静默切换为直连）</div>
              <div>{ipCheckError}</div>
            </div>
          )}
          {ipCheckResult && (
            <div className="space-y-2.5">
              <div className="p-3.5 rounded-[10px] bg-fx-bg2 border border-fx-border space-y-1.5">
                <div className="flex justify-between">
                  <span className="text-fx-tx2">测试通道</span>
                  <span className="font-mono font-medium">
                    {ipCheckResult.channelSummary}
                  </span>
                </div>
                <div className="flex justify-between">
                  <span className="text-fx-tx2">检测出口 IP</span>
                  <span className="font-mono font-bold text-fx-primary">
                    {ipCheckResult.ip}
                  </span>
                </div>
                <div className="flex justify-between">
                  <span className="text-fx-tx2">地区 / 运营商</span>
                  <span>
                    {ipCheckResult.region}{" "}
                    {ipCheckResult.isp ? `(${ipCheckResult.isp})` : ""}
                  </span>
                </div>
                <div className="flex justify-between">
                  <span className="text-fx-tx2">响应延迟</span>
                  <span className="font-mono">{ipCheckResult.latencyMs} ms</span>
                </div>
                <div className="flex justify-between">
                  <span className="text-fx-tx2">第三方检测服务</span>
                  <span className="font-mono text-[11px]">
                    {ipCheckResult.checkServiceUrl}
                  </span>
                </div>
              </div>
              <div className="p-2.5 rounded-[8px] bg-fx-warning/10 border border-fx-warning/25 text-fx-tx2 leading-relaxed">
                {ipCheckResult.scopeNotice}
              </div>
            </div>
          )}
        </div>
        <div className="px-5 py-3 bg-fx-bg2 border-t border-fx-border flex justify-end">
          <Button variant="primary" onClick={() => setIpCheckAcc(null)}>
            完成
          </Button>
        </div>
      </Modal>

      {/* Safe Delete Account Confirmation Modal (Section 6 & 17) */}
      <Modal
        open={Boolean(deleteTarget)}
        onClose={() => setDeleteTarget(null)}
        title={`确认删除账号 · ${deleteTarget?.nickname ?? ""}`}
        maxWidth="max-w-md"
      >
        <div className="p-5 space-y-3.5 text-[13px]">
          <p className="text-fx-tx2">
            请选择删除范围（默认仅移除智匣中的管理记录，保留本地独立浏览器目录以防误删已登录的会话数据）：
          </p>
          <div className="p-3 rounded-[9px] bg-fx-bg2 border border-fx-border space-y-2 text-xs">
            <div className="font-mono text-[11px] text-fx-tx2 break-all">
              独立目录 UUID: {deleteTarget?.profileUuid}
            </div>
            <label className="flex items-start gap-2 cursor-pointer pt-1">
              <input
                type="checkbox"
                className="accent-[var(--fx-danger)] mt-0.5"
                checked={permanentDeleteBrowserData}
                onChange={(e) =>
                  setPermanentDeleteBrowserData(e.target.checked)
                }
              />
              <span className="text-fx-danger font-medium">
                同时永久删除该账号的独立浏览器数据目录（包含已保存的登录状态与缓存，不可恢复）
              </span>
            </label>
          </div>
        </div>
        <div className="px-5 py-3 bg-fx-bg2 border-t border-fx-border flex justify-end gap-2">
          <Button variant="secondary" onClick={() => setDeleteTarget(null)}>
            取消
          </Button>
          <Button variant="danger" onClick={() => void handleConfirmDelete()}>
            <Trash2 size={13} />
            {permanentDeleteBrowserData ? "永久删除记录与数据" : "仅删除管理记录"}
          </Button>
        </div>
      </Modal>

      {/* Set Default Launch Mode Modal */}
      <Modal
        open={Boolean(defaultModeAcc)}
        onClose={() => setDefaultModeAcc(null)}
        title={`设置默认启动方式 · ${defaultModeAcc?.nickname ?? ""}`}
        maxWidth="max-w-md"
      >
        <div className="p-5 space-y-3.5 text-xs">
          <div>
            <label className="block font-semibold text-fx-tx2 mb-1">
              默认启动方式
            </label>
            <select
              value={defaultModeChoice}
              onChange={(e) => setDefaultModeChoice(e.target.value as LaunchMode)}
              className="w-full h-8.5 px-2.5 rounded-[8px] bg-fx-bg2 border border-fx-border2"
            >
              <option value="desktop_client">官方桌面客户端</option>
              <option value="browser_isolated">独立浏览器窗口</option>
              <option value="browser_app">App 应用窗口</option>
              <option value="default_browser">默认浏览器标签页</option>
              <option value="custom_exe">自定义 EXE 程序</option>
            </select>
          </div>
          {defaultModeChoice === "custom_exe" && (
            <div>
              <label className="block font-semibold text-fx-tx2 mb-1">
                本地应用程序路径 (.exe)
              </label>
              <div className="flex gap-1.5">
                <input
                  type="text"
                  value={defaultCustomExe}
                  onChange={(e) => setDefaultCustomExe(e.target.value)}
                  className="flex-1 h-8.5 px-2.5 rounded-[8px] bg-fx-bg2 border border-fx-border2 font-mono"
                />
                <Button
                  variant="secondary"
                  size="sm"
                  onClick={async () => {
                    const p = await hubApi.pickLocalExe("选择本地应用程序 (.exe)");
                    if (p) setDefaultCustomExe(p);
                  }}
                >
                  选择
                </Button>
              </div>
            </div>
          )}
          <p className="text-fx-tx2">
            保存后，直接点击该账号的「打开」按钮将使用此方式启动；下拉菜单里的临时打开不会改变此默认设置。
          </p>
        </div>
        <div className="px-5 py-3 bg-fx-bg2 border-t border-fx-border flex justify-end gap-2">
          <Button variant="secondary" onClick={() => setDefaultModeAcc(null)}>
            取消
          </Button>
          <Button variant="primary" onClick={() => void handleSaveDefaultMode()}>
            保存默认启动方式
          </Button>
        </div>
      </Modal>
    </div>
  );
}
