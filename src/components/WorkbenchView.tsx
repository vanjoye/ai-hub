import React, { useMemo } from "react";
import {
  AlertTriangle,
  Clock,
  ExternalLink,
  Layers,
  Pin,
  Play,
  Plus,
  Power,
  Star,
} from "lucide-react";
import { hubApi } from "../api";
import { useHubStore } from "../store/useHubStore";
import { AccountDto } from "../types";
import { Badge, Button, PlatformAvatar } from "./ui";
import { LaunchModeBadge, SplitLaunchButton } from "./SplitLaunchButton";

export function WorkbenchView() {
  const {
    accounts,
    platforms,
    runtimeMap,
    launchHistory,
    setNav,
    openAddAccountModal,
    openEditAccountModal,
    loadBootstrap,
    refreshRuntimes,
    notify,
  } = useHubStore();

  const activeAccounts = useMemo(
    () => accounts.filter((a) => !a.isArchived),
    [accounts]
  );

  const runningCount = useMemo(
    () => activeAccounts.filter((a) => runtimeMap[a.id]?.isRunning).length,
    [activeAccounts, runtimeMap]
  );

  const favoriteCount = useMemo(
    () => activeAccounts.filter((a) => a.isFavorite).length,
    [activeAccounts]
  );

  const expiringAccounts = useMemo(() => {
    return activeAccounts
      .filter(
        (a) =>
          a.subscription.daysRemaining !== null &&
          a.subscription.daysRemaining <= 7
      )
      .sort(
        (a, b) =>
          (a.subscription.daysRemaining ?? 999) -
          (b.subscription.daysRemaining ?? 999)
      );
  }, [activeAccounts]);

  const homeSpotlightAccounts = useMemo(() => {
    const pinned = activeAccounts.filter((a) => a.isPinned);
    const recent = [...activeAccounts]
      .filter((a) => !a.isPinned && a.lastLaunchedAt)
      .sort((a, b) => b.lastLaunchedAt.localeCompare(a.lastLaunchedAt));
    return [...pinned, ...recent].slice(0, 6);
  }, [activeAccounts]);

  const handleDefaultLaunch = async (acc: AccountDto) => {
    try {
      const res = await hubApi.launchAccountWithMode(acc.id);
      notify(res.message, "success");
      await loadBootstrap();
      window.setTimeout(() => void refreshRuntimes(), 700);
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
      const res = await hubApi.launchAccountWithMode(acc.id, tempMode, tempBrowser);
      notify(res.message, "success");
      await loadBootstrap();
      window.setTimeout(() => void refreshRuntimes(), 700);
    } catch (err) {
      notify(String(err), "error");
    }
  };

  const handleCloseAll = async () => {
    try {
      const count = await hubApi.closeAllBrowsers();
      await refreshRuntimes();
      notify(
        count > 0 ? `已正常关闭 ${count} 个受管浏览器窗口` : "当前无运行中的账号窗口",
        "info"
      );
    } catch (err) {
      notify(String(err), "error");
    }
  };

  const renderExpireBadge = (days: number | null) => {
    if (days === null) return null;
    if (days < 0) return <Badge tone="danger">已过期 {Math.abs(days)} 天</Badge>;
    if (days === 0) return <Badge tone="danger">今日到期</Badge>;
    if (days <= 3) return <Badge tone="danger">{days} 天后到期</Badge>;
    return <Badge tone="warning">{days} 天后到期</Badge>;
  };

  return (
    <div className="flex-1 flex flex-col h-screen overflow-hidden fx-page-enter">
      {/* Header */}
      <header className="h-14 px-6 border-b border-fx-border flex items-center justify-between bg-fx-bg shrink-0">
        <div>
          <h1 className="text-[17px] font-bold text-fx-tx">工作台概览</h1>
        </div>
        <div className="flex items-center gap-2.5">
          {runningCount > 0 && (
            <Button variant="secondary" size="sm" onClick={() => void handleCloseAll()}>
              <Power size={13} />
              关闭运行中窗口 ({runningCount})
            </Button>
          )}
          <Button variant="primary" size="md" onClick={() => openAddAccountModal()}>
            <Plus size={15} />
            添加账号
          </Button>
        </div>
      </header>

      {/* Body */}
      <div className="flex-1 overflow-y-auto p-6 space-y-6">
        {/* Top 4 Stat Cards */}
        <div className="grid grid-cols-2 lg:grid-cols-4 gap-4">
          <button
            type="button"
            onClick={() => setNav("all")}
            className="text-left p-4 rounded-[12px] bg-fx-card border border-fx-border hover:border-fx-border2 shadow-sm transition-colors cursor-pointer"
          >
            <div className="flex items-center justify-between text-fx-tx2 text-xs font-medium">
              <span>账号总数</span>
              <Layers size={15} className="text-fx-primary" />
            </div>
            <div className="mt-2 text-2xl font-bold font-mono text-fx-tx">
              {activeAccounts.length}
            </div>
            <div className="mt-1 text-[11.5px] text-fx-tx2">
              本地独立 UUID 环境隔离
            </div>
          </button>

          <button
            type="button"
            onClick={() => setNav("all")}
            className="text-left p-4 rounded-[12px] bg-fx-card border border-fx-border hover:border-fx-border2 shadow-sm transition-colors cursor-pointer"
          >
            <div className="flex items-center justify-between text-fx-tx2 text-xs font-medium">
              <span>正在运行</span>
              <span
                className={`w-2.5 h-2.5 rounded-full ${
                  runningCount > 0 ? "bg-fx-success" : "bg-fx-border2"
                }`}
              />
            </div>
            <div className="mt-2 text-2xl font-bold font-mono text-fx-success">
              {runningCount}
            </div>
            <div className="mt-1 text-[11.5px] text-fx-tx2">
              实时进程与文件锁状态
            </div>
          </button>

          <button
            type="button"
            onClick={() => setNav("favorites")}
            className="text-left p-4 rounded-[12px] bg-fx-card border border-fx-border hover:border-fx-border2 shadow-sm transition-colors cursor-pointer"
          >
            <div className="flex items-center justify-between text-fx-tx2 text-xs font-medium">
              <span>已收藏</span>
              <Star size={15} className="text-fx-warning" />
            </div>
            <div className="mt-2 text-2xl font-bold font-mono text-fx-tx">
              {favoriteCount}
            </div>
            <div className="mt-1 text-[11.5px] text-fx-tx2">
              可在托盘菜单一键打开
            </div>
          </button>

          <div className="p-4 rounded-[12px] bg-fx-card border border-fx-border shadow-sm">
            <div className="flex items-center justify-between text-fx-tx2 text-xs font-medium">
              <span>即将到期 (≤7天)</span>
              <AlertTriangle
                size={15}
                className={
                  expiringAccounts.length > 0 ? "text-fx-warning" : "text-fx-tx3"
                }
              />
            </div>
            <div className="mt-2 text-2xl font-bold font-mono text-fx-warning">
              {expiringAccounts.length}
            </div>
            <div className="mt-1 text-[11.5px] text-fx-tx2">
              支持 7天 / 3天 / 当天提醒
            </div>
          </div>
        </div>

        {/* Pinned & Recent Accounts */}
        <section className="space-y-3">
          <div className="flex items-center justify-between">
            <h2 className="text-[14.5px] font-semibold text-fx-tx flex items-center gap-2">
              <Pin size={14} className="text-fx-accent" />
              首页固定与最近使用账号
            </h2>
            <Button variant="ghost" size="sm" onClick={() => setNav("all")}>
              查看全部账号
            </Button>
          </div>

          {homeSpotlightAccounts.length === 0 ? (
            <div className="p-6 rounded-[12px] bg-fx-bg2 border border-dashed border-fx-border2 text-center space-y-2">
              <div className="text-[13.5px] font-medium text-fx-tx">
                尚未添加任何 AI 账号
              </div>
              <p className="text-xs text-fx-tx2 max-w-md mx-auto">
                点击右上角「添加账号」创建专属独立浏览器环境，无需填写账号密码，在打开的本机 Edge / Chrome 中正常登录即可长期保持登录态。
              </p>
            </div>
          ) : (
            <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-3.5">
              {homeSpotlightAccounts.map((acc) => {
                const running = Boolean(runtimeMap[acc.id]?.isRunning);
                return (
                  <div
                    key={acc.id}
                    className="p-3.5 rounded-[11px] bg-fx-card border border-fx-border hover:border-fx-border2 flex items-center justify-between gap-3 shadow-sm"
                  >
                    <div className="flex items-center gap-3 min-w-0">
                      <PlatformAvatar
                        icon={acc.platformIcon}
                        color={acc.platformColor}
                      />
                      <div className="min-w-0">
                        <div className="flex items-center gap-1.5">
                          <span className="font-semibold text-[13.5px] truncate">
                            {acc.nickname}
                          </span>
                          <LaunchModeBadge acc={acc} />
                          {acc.isPinned && (
                            <Badge tone="accent" className="px-1.5 py-0 text-[10px]">
                              固定
                            </Badge>
                          )}
                        </div>
                        <div className="text-[11.5px] text-fx-tx2 truncate">
                          {acc.platformName} · {acc.networkLabel} ·{" "}
                          {running ? "🟢 运行中" : "⚪ 未打开"}
                        </div>
                      </div>
                    </div>
                    <SplitLaunchButton
                      acc={acc}
                      isRunning={running}
                      onDefaultLaunch={(a) => void handleDefaultLaunch(a)}
                      onTempLaunch={(a, m, b) => void handleTempLaunch(a, m, b)}
                      onOpenDefaultSettings={(a) => openEditAccountModal(a)}
                    />
                  </div>
                );
              })}
            </div>
          )}
        </section>

        {/* Quick Platform Entries */}
        <section className="space-y-3">
          <div className="flex items-center justify-between">
            <h2 className="text-[14.5px] font-semibold text-fx-tx">
              常用平台快捷入口
            </h2>
            <Button variant="ghost" size="sm" onClick={() => setNav("platforms")}>
              管理平台
            </Button>
          </div>
          <div className="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-6 gap-2.5">
            {platforms
              .filter((p) => p.enabled)
              .map((p) => {
                const cnt = activeAccounts.filter(
                  (a) => a.platformId === p.platformId
                ).length;
                return (
                  <button
                    key={p.platformId}
                    type="button"
                    onClick={() =>
                      cnt > 0
                        ? setNav(`platform:${p.platformId}`)
                        : openAddAccountModal(p.platformId)
                    }
                    className="p-2.5 rounded-[10px] bg-fx-card border border-fx-border hover:bg-fx-hover flex items-center gap-2.5 text-left transition-colors cursor-pointer"
                  >
                    <PlatformAvatar icon={p.icon} color={p.color} size="sm" />
                    <div className="min-w-0">
                      <div className="text-[12.5px] font-medium text-fx-tx truncate">
                        {p.platformName}
                      </div>
                      <div className="text-[11px] text-fx-tx2">
                        {cnt > 0 ? `${cnt} 个账号` : "+ 添加账号"}
                      </div>
                    </div>
                  </button>
                );
              })}
          </div>
        </section>

        {/* Bottom 2 Columns: 7-day Expiration Alerts & Launch History */}
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-5">
          <section className="p-4 rounded-[12px] bg-fx-card border border-fx-border space-y-3">
            <h2 className="text-[14px] font-semibold text-fx-tx flex items-center gap-2">
              <AlertTriangle size={14} className="text-fx-warning" />
              未来七天订阅到期提醒
            </h2>
            {expiringAccounts.length === 0 ? (
              <div className="text-xs text-fx-tx2 py-4 text-center">
                未来 7 天内暂无即将到期的订阅账号
              </div>
            ) : (
              <div className="divide-y divide-fx-border">
                {expiringAccounts.map((acc) => (
                  <div
                    key={acc.id}
                    className="py-2.5 flex items-center justify-between gap-2 text-xs"
                  >
                    <div className="min-w-0">
                      <span className="font-semibold text-fx-tx">
                        {acc.nickname}
                      </span>{" "}
                      <span className="text-fx-tx2">
                        ({acc.platformName} · {acc.subscription.planType})
                      </span>
                      <div className="text-fx-tx2 font-mono mt-0.5">
                        到期日: {acc.subscription.expireDate}
                      </div>
                    </div>
                    {renderExpireBadge(acc.subscription.daysRemaining)}
                  </div>
                ))}
              </div>
            )}
          </section>

          <section className="p-4 rounded-[12px] bg-fx-card border border-fx-border space-y-3">
            <h2 className="text-[14px] font-semibold text-fx-tx flex items-center gap-2">
              <Clock size={14} className="text-fx-primary" />
              最近启动与切换记录
            </h2>
            {launchHistory.length === 0 ? (
              <div className="text-xs text-fx-tx2 py-4 text-center">
                暂无浏览器启动记录
              </div>
            ) : (
              <div className="divide-y divide-fx-border max-h-56 overflow-y-auto">
                {launchHistory.slice(0, 8).map((item) => (
                  <div
                    key={item.id}
                    className="py-2 flex items-center justify-between gap-2 text-xs"
                  >
                    <div className="min-w-0 truncate">
                      <span className="font-medium text-fx-tx">
                        {item.accountNickname}
                      </span>{" "}
                      <span className="text-fx-tx2">
                        ({item.platformName} · {item.actionType} · {item.networkLabel})
                      </span>
                    </div>
                    <span className="font-mono text-[11px] text-fx-tx2 shrink-0">
                      {item.launchedAt.slice(5)}
                    </span>
                  </div>
                ))}
              </div>
            )}
          </section>
        </div>
      </div>
    </div>
  );
}
