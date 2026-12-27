import React, { useEffect, useState } from "react";
import { AlertCircle, Check, ShieldCheck } from "lucide-react";
import { hubApi } from "../api";
import { useHubStore } from "../store/useHubStore";
import { AccountInput } from "../types";
import { Button, Modal } from "./ui";

const PLAN_OPTIONS = ["Free", "Plus", "Pro", "Max", "Team", "Enterprise", "API", "自定义"];
const DOMESTIC_IDS = ["deepseek", "doubao", "kimi", "qianwen", "yuanbao"];

export function AccountModal() {
  const {
    accountModalOpen,
    editingAccount,
    defaultModalPlatformId,
    closeAccountModal,
    platforms,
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

            {/* 9. Browser & Open Mode */}
            <div>
              <label className="block text-xs font-semibold text-fx-tx2 mb-1">
                6. 独立浏览器与窗口模式
              </label>
              <div className="grid grid-cols-2 gap-1.5">
                <select
                  className={inputCls}
                  value={form.browser}
                  onChange={(e) => setForm({ ...form, browser: e.target.value })}
                >
                  <option value="edge">Microsoft Edge</option>
                  <option value="chrome">Google Chrome</option>
                </select>
                <select
                  className={inputCls}
                  value={form.windowMode}
                  onChange={(e) => setForm({ ...form, windowMode: e.target.value })}
                >
                  <option value="standard">普通独立窗口</option>
                  <option value="app">App 应用窗口模式</option>
                </select>
              </div>
            </div>

            {/* 10. Network Config */}
            <div>
              <label className="block text-xs font-semibold text-fx-tx2 mb-1">
                7. 独立网络模式
              </label>
              <select
                className={inputCls}
                value={form.networkMode}
                onChange={(e) => setForm({ ...form, networkMode: e.target.value })}
              >
                <option value="system">系统默认网络</option>
                <option value="direct">直连 (不走代理)</option>
                <option value="proxy">指定独立代理配置</option>
              </select>
            </div>

            <div>
              <label className="block text-xs font-semibold text-fx-tx2 mb-1">
                8. 绑定代理节点（网络管理中可新增端口）
              </label>
              <select
                className={inputCls}
                disabled={form.networkMode !== "proxy"}
                value={form.proxyConfigId}
                onChange={(e) => setForm({ ...form, proxyConfigId: e.target.value })}
              >
                <option value="">请选择代理端口...</option>
                {proxies.map((px) => (
                  <option key={px.id} value={px.id}>
                    {px.name} ({px.proxyType.toUpperCase()} {px.host}:{px.port})
                    {px.browserAuthUnsupported ? " [含认证暂不支持浏览器]" : ""}
                  </option>
                ))}
              </select>
            </div>

            {form.networkMode === "proxy" && selectedProxy?.browserAuthUnsupported && (
              <div className="sm:col-span-2 p-2.5 rounded-[8px] bg-fx-warning/15 border border-fx-warning/30 text-fx-warning text-xs flex items-center gap-2">
                <AlertCircle size={15} className="shrink-0" />
                <span>
                  该代理配置包含账号密码认证：为杜绝密码明文出现在浏览器启动命令行参数中，当前版本已标记暂不支持直接启动认证代理，请优先使用本地无认证代理分流端口（如 127.0.0.1:7890）。
                </span>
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
