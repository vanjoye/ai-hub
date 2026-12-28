import React, { useEffect, useState } from "react";
import {
  AlertCircle,
  Check,
  FolderOpen,
  Monitor,
  Play,
  RefreshCw,
  ShieldCheck,
} from "lucide-react";
import { hubApi } from "../api";
import { useHubStore } from "../store/useHubStore";
import { AccountInput, LaunchMode } from "../types";
import { Badge, Button, Modal } from "./ui";

const PLAN_OPTIONS = ["Free", "Plus", "Pro", "Max", "Team", "Enterprise", "API", "自定义"];
const DOMESTIC_IDS = ["deepseek", "doubao", "kimi", "qianwen", "yuanbao"];

export function AccountModal() {
  const {
    accountModalOpen,
    editingAccount,
    defaultModalPlatformId,
    closeAccountModal,
    platforms,
    desktopClients,
    setDesktopClients,
    groups,
    proxies,
    runtimeMap,
    loadBootstrap,
    notify,
  } = useHubStore();

  const [form, setForm] = useState<AccountInput>({
    platformId: "chatgpt",
    nickname: "",
    notes: "",
    email: "",
    groupId: "",
    tagNames: [],
    planType: "Free",
    startDate: "",
    expireDate: "",
    customResetTime: "",
    quotaStatus: "unknown",
    quotaText: "",
    launchMode: "browser_isolated",
    customExePath: "",
    browser: "edge",
    windowMode: "standard",
    networkMode: "system",
    proxyConfigId: "",
    customUrl: "",
    isFavorite: false,
    isPinned: false,
  });

  const [tagInput, setTagInput] = useState("");
  const [newGroupName, setNewGroupName] = useState("");
  const [saving, setSaving] = useState(false);
  const [detectingClients, setDetectingClients] = useState(false);

  useEffect(() => {
    if (!accountModalOpen) return;
    if (editingAccount) {
      setForm({
        id: editingAccount.id,
        platformId: editingAccount.platformId,
        nickname: editingAccount.nickname,
        notes: editingAccount.notes,
        email: editingAccount.email,
        groupId: editingAccount.groupId,
        tagNames: editingAccount.tags.map((t) => t.name),
        planType: editingAccount.subscription.planType || "Free",
        startDate: editingAccount.subscription.startDate || "",
        expireDate: editingAccount.subscription.expireDate || "",
        customResetTime: editingAccount.subscription.customResetTime || "",
        quotaStatus: editingAccount.usage.statusCode || "unknown",
        quotaText:
          editingAccount.usage.statusCode === "known"
            ? editingAccount.usage.displayText
            : "",
        launchMode:
          (editingAccount.launchMode as LaunchMode) ||
          (editingAccount.windowMode === "app"
            ? "browser_app"
            : "browser_isolated"),
        customExePath: editingAccount.customExePath || "",
        browser: editingAccount.browser,
        windowMode: editingAccount.windowMode,
        networkMode: editingAccount.networkMode,
        proxyConfigId: editingAccount.proxyConfigId,
        customUrl: editingAccount.customUrl,
        isFavorite: editingAccount.isFavorite,
        isPinned: editingAccount.isPinned,
      });
      setTagInput(editingAccount.tags.map((t) => t.name).join(", "));
    } else {
      const pid = defaultModalPlatformId || "chatgpt";
      const plat = platforms.find((p) => p.platformId === pid) ?? platforms[0];
      const isDomestic = DOMESTIC_IDS.includes(pid);
      setForm({
        platformId: plat?.platformId ?? "chatgpt",
        nickname: plat ? `${plat.platformName} 账号` : "",
        notes: "",
        email: "",
        groupId: groups[0]?.id ?? "",
        tagNames: [],
        planType: isDomestic ? "Free" : "Plus",
        startDate: "",
        expireDate: "",
        customResetTime: "",
        quotaStatus: "unknown",
        quotaText: "",
        launchMode: "browser_isolated",
        customExePath: "",
        browser: "edge",
        windowMode: "standard",
        networkMode: isDomestic ? "direct" : proxies.length > 0 ? "proxy" : "system",
        proxyConfigId: !isDomestic && proxies.length > 0 ? proxies[0].id : "",
        customUrl: "",
        isFavorite: false,
        isPinned: false,
      });
      setTagInput("");
    }
    setNewGroupName("");
  }, [accountModalOpen, editingAccount, defaultModalPlatformId, platforms, groups, proxies]);

  const selectedProxy = proxies.find((p) => p.id === form.proxyConfigId);
  const selectedPlatform = platforms.find((p) => p.platformId === form.platformId);
  const selectedClient = desktopClients.find((c) => c.platformId === form.platformId);

  const handleRedetectClients = async () => {
    setDetectingClients(true);
    try {
      const updated = await hubApi.detectDesktopClients();
      setDesktopClients(updated);
      notify("已完成本机桌面客户端重新检测", "success");
    } catch (err) {
      notify(String(err), "error");
    } finally {
      setDetectingClients(false);
    }
  };

  const handlePickManualClient = async () => {
    try {
      const picked = await hubApi.pickLocalExe(
        `手动关联 ${selectedPlatform?.platformName ?? ""} 客户端程序`
      );
      if (!picked) return;
      const updated = await hubApi.setManualDesktopClient(form.platformId, picked);
      setDesktopClients(updated);
      notify("已手动关联并验证本地客户端程序", "success");
    } catch (err) {
      notify(String(err), "error");
    }
  };

  const handleClearManualClient = async () => {
    try {
      const updated = await hubApi.clearManualDesktopClient(form.platformId);
      setDesktopClients(updated);
      notify("已恢复自动检测", "info");
    } catch (err) {
      notify(String(err), "error");
    }
  };

  const handleTestClientLaunch = async () => {
    try {
      const res = await hubApi.testDesktopClientLaunch(form.platformId);
      notify(res.message, "success");
    } catch (err) {
      notify(String(err), "error");
    }
  };

  const handlePickCustomExe = async () => {
    try {
      const picked = await hubApi.pickLocalExe("选择自定义本地应用程序 (.exe)");
      if (!picked) return;
      setForm((prev) => ({ ...prev, customExePath: picked }));
    } catch (err) {
      notify(String(err), "error");
    }
  };

  const handleTestCustomExe = async () => {
    if (!form.customExePath.trim()) {
      notify("请先选择本地 .exe 应用程序", "warning");
      return;
    }
    try {
      const res = await hubApi.testCustomExeLaunch(form.customExePath);
      notify(res.message, "success");
    } catch (err) {
      notify(String(err), "error");
    }
  };

  const handlePlatformChange = (pid: string) => {
    const plat = platforms.find((p) => p.platformId === pid);
    const isDomestic = DOMESTIC_IDS.includes(pid);
    setForm((prev) => ({
      ...prev,
      platformId: pid,
      nickname: !prev.id && plat ? `${plat.platformName} 账号` : prev.nickname,
      networkMode: !prev.id
        ? isDomestic
          ? "direct"
          : proxies.length > 0
          ? "proxy"
          : "system"
        : prev.networkMode,
      proxyConfigId:
        !prev.id && !isDomestic && proxies.length > 0
          ? proxies[0].id
          : prev.proxyConfigId,
    }));
  };

  const handleQuickCreateGroup = async () => {
    if (!newGroupName.trim()) return;
    try {
      const updated = await hubApi.createGroup(newGroupName.trim(), "#24837B");
      await loadBootstrap();
      const created = updated.find((g) => g.name === newGroupName.trim());
      if (created) {
        setForm((f) => ({ ...f, groupId: created.id }));
      }
      setNewGroupName("");
    } catch (err) {
      notify(String(err), "error");
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setSaving(true);
    try {
      const parsedTags = tagInput
        .split(/[,，]/)
        .map((s) => s.trim())
        .filter(Boolean);

      const wasRunning = editingAccount
        ? Boolean(runtimeMap[editingAccount.id]?.isRunning)
        : false;
      const networkChanged =
        editingAccount &&
        (editingAccount.networkMode !== form.networkMode ||
          editingAccount.proxyConfigId !== form.proxyConfigId);

      await hubApi.saveAccount({
        ...form,
        tagNames: parsedTags,
      });
      await loadBootstrap();
      closeAccountModal();

      if (wasRunning && networkChanged) {
        notify(
          "账号网络配置已保存。注意：该账号当前正在运行，请关闭并重新打开该账号窗口以使新代理生效。",
          "warning"
        );
      } else {
        notify(
          editingAccount ? "已保存账号配置" : "已创建账号并生成独立浏览器隔离目录",
          "success"
        );
      }
    } catch (err) {
      notify(String(err), "error");
    } finally {
      setSaving(false);
    }
  };

  const inputCls =
    "w-full h-8.5 px-2.5 rounded-[8px] bg-fx-bg2 border border-fx-border2 text-[13px] text-fx-tx focus:outline-none focus:border-fx-primary";

  return (
    <Modal
      open={accountModalOpen}
      onClose={closeAccountModal}
      title={editingAccount ? `编辑账号 · ${editingAccount.nickname}` : "添加 AI 账号"}
      maxWidth="max-w-2xl"
    >
      <form onSubmit={(e) => void handleSubmit(e)} className="flex flex-col overflow-hidden">
        <div className="p-5 overflow-y-auto space-y-4 max-h-[74vh]">
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-3.5">
            {/* 1. Platform */}
            <div>
              <label className="block text-xs font-semibold text-fx-tx2 mb-1">
                1. 所属平台 *
              </label>
              <select
                className={inputCls}
                value={form.platformId}
                onChange={(e) => handlePlatformChange(e.target.value)}
              >
                {platforms.map((p) => (
                  <option key={p.platformId} value={p.platformId}>
                    {p.platformName} ({p.category})
                  </option>
                ))}
              </select>
            </div>

            {/* 2. Nickname */}
            <div>
              <label className="block text-xs font-semibold text-fx-tx2 mb-1">
                2. 账号昵称 *
              </label>
              <input
                required
                type="text"
                placeholder="例如：主账号 Plus / 投研专用号"
                className={inputCls}
                value={form.nickname}
                onChange={(e) => setForm({ ...form, nickname: e.target.value })}
              />
            </div>

            {/* 4. Email (optional) */}
            <div>
              <label className="block text-xs font-semibold text-fx-tx2 mb-1">
                3. 关联邮箱标识（可选，不填密码）
              </label>
              <input
                type="text"
                placeholder="仅作区分备忘，如 work@example.com"
                className={inputCls}
                value={form.email}
                onChange={(e) => setForm({ ...form, email: e.target.value })}
              />
            </div>

            {/* 5. Account Group */}
            <div>
              <label className="block text-xs font-semibold text-fx-tx2 mb-1">
                4. 账号分组
              </label>
              <div className="flex gap-1.5">
                <select
                  className={inputCls}
                  value={form.groupId}
                  onChange={(e) => setForm({ ...form, groupId: e.target.value })}
                >
                  <option value="">未分组</option>
                  {groups.map((g) => (
                    <option key={g.id} value={g.id}>
                      {g.name}
                    </option>
                  ))}
                </select>
                <input
                  type="text"
                  placeholder="新建组"
                  className="w-20 h-8.5 px-2 rounded-[8px] bg-fx-bg2 border border-fx-border2 text-xs"
                  value={newGroupName}
                  onChange={(e) => setNewGroupName(e.target.value)}
                />
                {newGroupName.trim() && (
                  <Button
                    type="button"
                    size="sm"
                    onClick={() => void handleQuickCreateGroup()}
                  >
                    添加
                  </Button>
                )}
              </div>
            </div>

            {/* 6. Tags */}
            <div>
              <label className="block text-xs font-semibold text-fx-tx2 mb-1">
                5. 标签（多个标签用逗号分隔）
              </label>
              <input
                type="text"
                placeholder="例如：主力, 美区, 研报"
                className={inputCls}
                value={tagInput}
                onChange={(e) => setTagInput(e.target.value)}
              />
            </div>

            {/* 6. Launch Mode (Upgraded for V1.1) */}
            <div>
              <label className="block text-xs font-semibold text-fx-tx2 mb-1">
                6. 启动方式 *
              </label>
              <select
                className={inputCls}
                value={form.launchMode}
                onChange={(e) => {
                  const nextMode = e.target.value as LaunchMode;
                  setForm({
                    ...form,
                    launchMode: nextMode,
                    windowMode:
                      nextMode === "browser_app"
                        ? "app"
                        : nextMode === "browser_isolated"
                        ? "standard"
                        : form.windowMode,
                  });
                }}
              >
                <option value="desktop_client">官方桌面客户端</option>
                <option value="browser_isolated">独立浏览器窗口</option>
                <option value="browser_app">App 应用窗口</option>
                <option value="default_browser">默认浏览器标签页</option>
                <option value="custom_exe">自定义 EXE 程序</option>
              </select>
            </div>

            {/* Dynamic Launch Mode Panels */}
            {form.launchMode === "desktop_client" && (
              <div className="sm:col-span-2 p-3.5 rounded-[10px] bg-fx-bg2 border border-fx-border space-y-2.5 text-xs">
                <div className="flex items-center justify-between gap-2 flex-wrap">
                  <div className="flex items-center gap-2 font-semibold text-fx-tx">
                    <Monitor size={14} className="text-fx-primary" />
                    <span>
                      {selectedClient?.clientName ??
                        `${selectedPlatform?.platformName ?? "平台"} 官方客户端`}
                    </span>
                    {selectedClient?.installStatus === "detected" && (
                      <Badge tone="success">已检测到</Badge>
                    )}
                    {selectedClient?.installStatus === "manual" && (
                      <Badge tone="accent">已手动关联</Badge>
                    )}
                    {(!selectedClient ||
                      selectedClient.installStatus === "not_detected") && (
                      <Badge tone="warning">未检测到</Badge>
                    )}
                    {selectedClient?.isRunning && (
                      <Badge tone="success">运行中</Badge>
                    )}
                  </div>
                  <div className="flex items-center gap-1.5 flex-wrap">
                    <Button
                      type="button"
                      size="sm"
                      variant="secondary"
                      disabled={detectingClients}
                      onClick={() => void handleRedetectClients()}
                    >
                      <RefreshCw
                        size={11}
                        className={detectingClients ? "animate-spin" : ""}
                      />
                      重新检测
                    </Button>
                    <Button
                      type="button"
                      size="sm"
                      variant="secondary"
                      onClick={() => void handlePickManualClient()}
                    >
                      <FolderOpen size={11} />
                      手动关联
                    </Button>
                    {selectedClient?.manualOverride && (
                      <Button
                        type="button"
                        size="sm"
                        variant="ghost"
                        onClick={() => void handleClearManualClient()}
                      >
                        恢复自动
                      </Button>
                    )}
                    <Button
                      type="button"
                      size="sm"
                      variant="primary"
                      disabled={
                        !selectedClient ||
                        selectedClient.installStatus === "not_detected"
                      }
                      onClick={() => void handleTestClientLaunch()}
                    >
                      <Play size={11} />
                      启动测试
                    </Button>
                  </div>
                </div>

                <div className="font-mono text-[11px] text-fx-tx2 break-all bg-fx-card px-2.5 py-1.5 rounded-[7px] border border-fx-border">
                  {selectedClient?.installStatus === "not_detected" || !selectedClient
                    ? "未在本机开始菜单、Store 应用或常用目录中检测到官方客户端，可点击上方「手动关联」指定本地程序。"
                    : selectedClient.launchKind === "aumid"
                    ? `Store 应用标识: ${selectedClient.appId} (${selectedClient.detectionSource})`
                    : `程序路径: ${selectedClient.exePath} (${selectedClient.detectionSource})`}
                </div>

                <div className="text-[11.5px] text-fx-tx2 space-y-1 leading-relaxed">
                  <div>
                    · <strong>网络分流说明</strong>：桌面客户端使用 Windows 系统网络与 Mihomo Party / Clash 进程分流，不会继承账号绑定的浏览器代理参数。
                  </div>
                  <div>
                    · <strong>账号隔离说明</strong>：桌面客户端使用其自身登录环境；对于不支持多账号独立实例的客户端，所有关联账号可能共享同一登录状态。
                  </div>
                </div>
              </div>
            )}

            {(form.launchMode === "browser_isolated" ||
              form.launchMode === "browser_app") && (
              <>
                <div>
                  <label className="block text-xs font-semibold text-fx-tx2 mb-1">
                    7. 独立浏览器内核
                  </label>
                  <select
                    className={inputCls}
                    value={form.browser}
                    onChange={(e) => setForm({ ...form, browser: e.target.value })}
                  >
                    <option value="edge">Microsoft Edge (独立隔离目录)</option>
                    <option value="chrome">Google Chrome (独立隔离目录)</option>
                  </select>
                </div>

                <div>
                  <label className="block text-xs font-semibold text-fx-tx2 mb-1">
                    8. 独立网络模式
                  </label>
                  <select
                    className={inputCls}
                    value={form.networkMode}
                    onChange={(e) =>
                      setForm({ ...form, networkMode: e.target.value })
                    }
                  >
                    <option value="system">系统默认网络</option>
                    <option value="direct">直连 (不走代理)</option>
                    <option value="proxy">指定独立代理配置</option>
                  </select>
                </div>

                <div className="sm:col-span-2">
                  <label className="block text-xs font-semibold text-fx-tx2 mb-1">
                    绑定独立代理线路（浏览器独立环境使用账号绑定代理）
                  </label>
                  <select
                    className={inputCls}
                    disabled={form.networkMode !== "proxy"}
                    value={form.proxyConfigId}
                    onChange={(e) =>
                      setForm({ ...form, proxyConfigId: e.target.value })
                    }
                  >
                    <option value="">请选择代理线路...</option>
                    {proxies.map((px) => (
                      <option key={px.id} value={px.id}>
                        {px.name} ({px.proxyType.toUpperCase()} {px.host}:{px.port})
                        {px.browserAuthUnsupported ? " [含认证暂不支持浏览器]" : ""}
                      </option>
                    ))}
                  </select>
                </div>

                {form.networkMode === "proxy" &&
                  selectedProxy?.browserAuthUnsupported && (
                    <div className="sm:col-span-2 p-2.5 rounded-[8px] bg-fx-warning/15 border border-fx-warning/30 text-fx-warning text-xs flex items-center gap-2">
                      <AlertCircle size={15} className="shrink-0" />
                      <span>
                        该代理配置包含账号密码认证：为杜绝密码明文出现在浏览器启动命令行参数中，当前版本已标记暂不支持直接启动认证代理，请优先使用本地无认证代理分流端口（如 127.0.0.1:7890）。
                      </span>
                    </div>
                  )}
              </>
            )}

            {form.launchMode === "default_browser" && (
              <div className="sm:col-span-2 p-3 rounded-[9px] bg-fx-warning/10 border border-fx-warning/30 text-xs text-fx-tx2 flex items-start gap-2">
                <AlertCircle size={15} className="text-fx-warning shrink-0 mt-0.5" />
                <span>
                  将调用 Windows 默认浏览器的新标签页打开目标网址。提示：该模式会<strong>共享你日常默认浏览器的登录环境与网络设置</strong>，适合无需账号隔离的快速访问。
                </span>
              </div>
            )}

            {form.launchMode === "custom_exe" && (
              <div className="sm:col-span-2 p-3.5 rounded-[10px] bg-fx-bg2 border border-fx-border space-y-2 text-xs">
                <label className="block font-semibold text-fx-tx2">
                  本地应用程序路径 (.exe) *
                </label>
                <div className="flex items-center gap-2">
                  <input
                    required
                    type="text"
                    placeholder="请通过右侧按钮选择本地已安装的 .exe 程序..."
                    value={form.customExePath}
                    onChange={(e) =>
                      setForm({ ...form, customExePath: e.target.value })
                    }
                    className={`${inputCls} font-mono flex-1`}
                  />
                  <Button
                    type="button"
                    size="sm"
                    variant="secondary"
                    onClick={() => void handlePickCustomExe()}
                  >
                    <FolderOpen size={12} />
                    选择本地程序
                  </Button>
                  <Button
                    type="button"
                    size="sm"
                    variant="primary"
                    onClick={() => void handleTestCustomExe()}
                  >
                    <Play size={12} />
                    启动测试
                  </Button>
                </div>
                <div className="text-[11px] text-fx-tx2">
                  安全限制：仅允许选择经过路径与文件校验的本地 `.exe` 应用程序，严禁执行脚本解释器或任意 Shell 命令。
                </div>
              </div>
            )}

            {/* 7 & 8. Subscription & Expiration & Manual Quota */}
            <div>
              <label className="block text-xs font-semibold text-fx-tx2 mb-1">
                9. 订阅类型与开始日期
              </label>
              <div className="grid grid-cols-2 gap-1.5">
                <select
                  className={inputCls}
                  value={form.planType}
                  onChange={(e) => setForm({ ...form, planType: e.target.value })}
                >
                  {PLAN_OPTIONS.map((p) => (
                    <option key={p} value={p}>
                      {p}
                    </option>
                  ))}
                </select>
                <input
                  type="date"
                  className={`${inputCls} font-mono text-xs`}
                  title="订阅开始日期"
                  value={form.startDate}
                  onChange={(e) => setForm({ ...form, startDate: e.target.value })}
                />
              </div>
            </div>

            <div>
              <label className="block text-xs font-semibold text-fx-tx2 mb-1">
                10. 订阅到期日期 & 额度重置周期
              </label>
              <div className="grid grid-cols-2 gap-1.5">
                <input
                  type="date"
                  className={`${inputCls} font-mono text-xs`}
                  title="订阅到期日期"
                  value={form.expireDate}
                  onChange={(e) => setForm({ ...form, expireDate: e.target.value })}
                />
                <input
                  type="text"
                  placeholder="重置如: 每5小时"
                  className={inputCls}
                  value={form.customResetTime}
                  onChange={(e) =>
                    setForm({ ...form, customResetTime: e.target.value })
                  }
                />
              </div>
            </div>

            <div>
              <label className="block text-xs font-semibold text-fx-tx2 mb-1">
                11. 剩余额度显示状态（不伪造百分比）
              </label>
              <select
                className={inputCls}
                value={form.quotaStatus}
                onChange={(e) => setForm({ ...form, quotaStatus: e.target.value })}
              >
                <option value="unknown">未知</option>
                <option value="unsupported">暂不支持自动查询</option>
                <option value="manual_needed">需手动更新</option>
                <option value="known">手动记录剩余额度</option>
              </select>
            </div>

            <div>
              <label className="block text-xs font-semibold text-fx-tx2 mb-1">
                手动额度备注
              </label>
              <input
                type="text"
                disabled={form.quotaStatus !== "known"}
                placeholder="例如：Deep Research 本月剩 8 次"
                className={inputCls}
                value={form.quotaText}
                onChange={(e) => setForm({ ...form, quotaText: e.target.value })}
              />
            </div>

            {/* 11. Custom Launch URL */}
            <div className="sm:col-span-2">
              <label className="block text-xs font-semibold text-fx-tx2 mb-1">
                12. 自定义启动网址（留空则使用平台默认地址:{" "}
                <span className="font-mono">{selectedPlatform?.officialUrl}</span>）
              </label>
              <input
                type="url"
                placeholder="https://..."
                className={`${inputCls} font-mono`}
                value={form.customUrl}
                onChange={(e) => setForm({ ...form, customUrl: e.target.value })}
              />
            </div>

            {/* 3. Notes */}
            <div className="sm:col-span-2">
              <label className="block text-xs font-semibold text-fx-tx2 mb-1">
                账号备注
              </label>
              <input
                type="text"
                placeholder="用途说明或节点备忘（请勿填写账号密码）"
                className={inputCls}
                value={form.notes}
                onChange={(e) => setForm({ ...form, notes: e.target.value })}
              />
            </div>

            {/* 12. Favorite & Pin */}
            <div className="sm:col-span-2 flex items-center gap-6 pt-1">
              <label className="inline-flex items-center gap-2 text-[13px] cursor-pointer">
                <input
                  type="checkbox"
                  className="accent-[var(--fx-primary)] w-4 h-4"
                  checked={form.isFavorite}
                  onChange={(e) => setForm({ ...form, isFavorite: e.target.checked })}
                />
                <span>加入收藏账号</span>
              </label>
              <label className="inline-flex items-center gap-2 text-[13px] cursor-pointer">
                <input
                  type="checkbox"
                  className="accent-[var(--fx-accent)] w-4 h-4"
                  checked={form.isPinned}
                  onChange={(e) => setForm({ ...form, isPinned: e.target.checked })}
                />
                <span>固定到工作台首页</span>
              </label>
            </div>
          </div>

          <div className="p-3 rounded-[9px] bg-fx-bg2 border border-fx-border flex items-start gap-2.5 text-xs text-fx-tx2">
            <ShieldCheck size={16} className="text-fx-success shrink-0 mt-0.5" />
            <span>
              无需且禁止在此填写任何平台密码。保存后将自动分配独立 UUID 浏览器目录，点击「打开」后在真实 Edge / Chrome 浏览器中完成正常登录，Cookie 与会话数据完全由浏览器自身加密保存。
            </span>
          </div>
        </div>

        <div className="px-5 py-3.5 bg-fx-bg2 border-t border-fx-border flex items-center justify-end gap-2.5">
          <Button type="button" variant="secondary" onClick={closeAccountModal}>
            取消
          </Button>
          <Button type="submit" variant="primary" disabled={saving}>
            <Check size={14} />
            {saving ? "保存中..." : "保存账号"}
          </Button>
        </div>
      </form>
    </Modal>
  );
}
