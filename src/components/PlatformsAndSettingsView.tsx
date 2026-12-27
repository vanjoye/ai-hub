import React, { useEffect, useRef, useState } from "react";
import {
  Check,
  Database,
  Edit3,
  FolderOpen,
  Monitor,
  Moon,
  Plus,
  RotateCcw,
  Save,
  ShieldCheck,
  Sun,
  Trash2,
  Upload,
} from "lucide-react";
import { hubApi } from "../api";
import { useHubStore } from "../store/useHubStore";
import { PlatformDto, PlatformInput, ThemeSetting } from "../types";
import { Badge, Button, Modal, PlatformAvatar } from "./ui";

export function PlatformsManagerView() {
  const { platforms, loadBootstrap, notify } = useHubStore();
  const [modalOpen, setModalOpen] = useState(false);
  const [form, setForm] = useState<PlatformInput>({
    platformName: "",
    officialUrl: "https://",
    icon: "",
    color: "#205EA6",
    category: "自定义平台",
    sortOrder: 20,
    enabled: true,
    notes: "",
  });
  const iconFileRef = useRef<HTMLInputElement>(null);

  const openCreate = () => {
    setForm({
      platformName: "",
      officialUrl: "https://",
      icon: "",
      color: "#205EA6",
      category: "自定义平台",
      sortOrder: platforms.length + 1,
      enabled: true,
      notes: "",
    });
    setModalOpen(true);
  };

  const openEdit = (p: PlatformDto) => {
    setForm({
      platformId: p.platformId,
      platformName: p.platformName,
      officialUrl: p.officialUrl,
      icon: p.icon,
      color: p.color,
      category: p.category,
      sortOrder: p.sortOrder,
      enabled: p.enabled,
      notes: p.notes,
    });
    setModalOpen(true);
  };

  const handleUploadIcon = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    if (file.size > 128 * 1024) {
      notify("本地图标文件请控制在 128KB 以内（推荐 PNG / SVG / ICO）", "warning");
      return;
    }
    const reader = new FileReader();
    reader.onload = () => {
      setForm((f) => ({ ...f, icon: String(reader.result ?? "") }));
    };
    reader.readAsDataURL(file);
    e.target.value = "";
  };

  const handleSave = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await hubApi.savePlatform(form);
      setModalOpen(false);
      await loadBootstrap();
      notify("平台配置已更新", "success");
    } catch (err) {
      notify(String(err), "error");
    }
  };

  const handleToggleEnabled = async (p: PlatformDto) => {
    await hubApi.savePlatform({
      platformId: p.platformId,
      platformName: p.platformName,
      officialUrl: p.officialUrl,
      icon: p.icon,
      color: p.color,
      category: p.category,
      sortOrder: p.sortOrder,
      enabled: !p.enabled,
      notes: p.notes,
    });
    await loadBootstrap();
  };

  const handleRemove = async (p: PlatformDto) => {
    try {
      await hubApi.removeCustomPlatform(p.platformId);
      await loadBootstrap();
      notify(`已删除自定义平台「${p.platformName}」`, "info");
    } catch (err) {
      notify(String(err), "error");
    }
  };

  return (
    <div className="flex-1 flex flex-col h-screen overflow-hidden fx-page-enter">
      <header className="h-14 px-6 border-b border-fx-border bg-fx-bg flex items-center justify-between shrink-0">
        <div className="flex items-center gap-3">
          <h1 className="text-[17px] font-bold text-fx-tx">AI 平台管理</h1>
          <Badge tone="neutral">{platforms.length} 个平台</Badge>
        </div>
        <Button variant="primary" size="md" onClick={openCreate}>
          <Plus size={15} />
          添加自定义平台
        </Button>
      </header>

      <div className="flex-1 overflow-y-auto p-6">
        <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-3.5">
          {platforms.map((p) => (
            <div
              key={p.platformId}
              className="p-4 rounded-[12px] bg-fx-card border border-fx-border flex flex-col gap-2.5 shadow-sm"
            >
              <div className="flex items-center justify-between gap-2">
                <div className="flex items-center gap-2.5 min-w-0">
                  <PlatformAvatar icon={p.icon} color={p.color} />
                  <div className="min-w-0">
                    <div className="font-semibold text-sm truncate">
                      {p.platformName}
                    </div>
                    <div className="text-[11px] font-mono text-fx-tx2 truncate">
                      {p.officialUrl}
                    </div>
                  </div>
                </div>
                <Badge tone={p.enabled ? "success" : "neutral"}>
                  {p.enabled ? "启用" : "已隐藏"}
                </Badge>
              </div>

              {p.notes && <div className="text-xs text-fx-tx2">{p.notes}</div>}

              <div className="flex items-center justify-between pt-1 mt-auto text-xs">
                <span className="text-fx-tx3">
                  排序 #{p.sortOrder} · {p.isBuiltin ? "内置平台" : "自定义平台"}
                </span>
                <div className="flex items-center gap-1">
                  <Button
                    variant="secondary"
                    size="sm"
                    onClick={() => void handleToggleEnabled(p)}
                  >
                    {p.enabled ? "禁用" : "启用"}
                  </Button>
                  <Button
                    variant="ghost"
                    size="icon"
                    onClick={() => openEdit(p)}
                  >
                    <Edit3 size={14} />
                  </Button>
                  {!p.isBuiltin && (
                    <Button
                      variant="ghost"
                      size="icon"
                      onClick={() => void handleRemove(p)}
                    >
                      <Trash2 size={14} className="text-fx-danger" />
                    </Button>
                  )}
                </div>
              </div>
            </div>
          ))}
        </div>
      </div>

      <Modal
        open={modalOpen}
        onClose={() => setModalOpen(false)}
        title={form.platformId ? "编辑平台配置" : "添加自定义 AI 平台"}
        maxWidth="max-w-lg"
      >
        <form onSubmit={(e) => void handleSave(e)}>
          <div className="p-5 space-y-3.5 text-xs">
            <div className="grid grid-cols-2 gap-3">
              <div>
                <label className="block font-semibold text-fx-tx2 mb-1">
                  网站名称 *
                </label>
                <input
                  required
                  type="text"
                  placeholder="例如：Perplexity / 秘塔搜索"
                  value={form.platformName}
                  onChange={(e) =>
                    setForm({ ...form, platformName: e.target.value })
                  }
                  className="w-full h-8.5 px-2.5 rounded-[8px] bg-fx-bg2 border border-fx-border2"
                />
              </div>
              <div>
                <label className="block font-semibold text-fx-tx2 mb-1">
                  分类标签
                </label>
                <input
                  type="text"
                  value={form.category}
                  onChange={(e) =>
                    setForm({ ...form, category: e.target.value })
                  }
                  className="w-full h-8.5 px-2.5 rounded-[8px] bg-fx-bg2 border border-fx-border2"
                />
              </div>

              <div className="col-span-2">
                <label className="block font-semibold text-fx-tx2 mb-1">
                  网站地址 *（仅允许 HTTPS/HTTP，严格拦截 javascript/file/data 等危险协议）
                </label>
                <input
                  required
                  type="url"
                  value={form.officialUrl}
                  onChange={(e) =>
                    setForm({ ...form, officialUrl: e.target.value })
                  }
                  className="w-full h-8.5 px-2.5 rounded-[8px] bg-fx-bg2 border border-fx-border2 font-mono"
                />
              </div>

              <div>
                <label className="block font-semibold text-fx-tx2 mb-1">
                  文字简称或本地上传图标
                </label>
                <div className="flex items-center gap-1.5">
                  <input
                    type="text"
                    placeholder="简称如 PPLX"
                    value={form.icon.startsWith("data:image/") ? "[已上传本地图标]" : form.icon}
                    onChange={(e) => setForm({ ...form, icon: e.target.value })}
                    className="flex-1 h-8.5 px-2.5 rounded-[8px] bg-fx-bg2 border border-fx-border2"
                  />
                  <input
                    ref={iconFileRef}
                    type="file"
                    accept="image/*"
                    className="hidden"
                    onChange={handleUploadIcon}
                  />
                  <Button
                    type="button"
                    variant="secondary"
                    size="sm"
                    onClick={() => iconFileRef.current?.click()}
                  >
                    <Upload size={12} />
                    上传
                  </Button>
                </div>
              </div>

              <div className="grid grid-cols-2 gap-2">
                <div>
                  <label className="block font-semibold text-fx-tx2 mb-1">
                    自定义颜色
                  </label>
                  <input
                    type="color"
                    value={form.color}
                    onChange={(e) => setForm({ ...form, color: e.target.value })}
                    className="w-full h-8.5 p-1 rounded-[8px] bg-fx-bg2 border border-fx-border2 cursor-pointer"
                  />
                </div>
                <div>
                  <label className="block font-semibold text-fx-tx2 mb-1">
                    排序序号
                  </label>
                  <input
                    type="number"
                    value={form.sortOrder ?? 20}
                    onChange={(e) =>
                      setForm({ ...form, sortOrder: Number(e.target.value) })
                    }
                    className="w-full h-8.5 px-2 rounded-[8px] bg-fx-bg2 border border-fx-border2 font-mono"
                  />
                </div>
              </div>

              <div className="col-span-2">
                <label className="block font-semibold text-fx-tx2 mb-1">
                  备注说明
                </label>
                <input
                  type="text"
                  value={form.notes}
                  onChange={(e) => setForm({ ...form, notes: e.target.value })}
                  className="w-full h-8.5 px-2.5 rounded-[8px] bg-fx-bg2 border border-fx-border2"
                />
              </div>
            </div>
          </div>
          <div className="px-5 py-3 bg-fx-bg2 border-t border-fx-border flex justify-end gap-2">
            <Button
              type="button"
              variant="secondary"
              onClick={() => setModalOpen(false)}
            >
              取消
            </Button>
            <Button type="submit" variant="primary">
              <Check size={14} />
              保存平台
            </Button>
          </div>
        </form>
      </Modal>
    </div>
  );
}

export function SettingsView() {
  const {
    themeSetting,
    setThemeSetting,
    settings,
    system,
    loadBootstrap,
    notify,
  } = useHubStore();

  const [edgePath, setEdgePath] = useState(settings.custom_edge_path || "");
  const [chromePath, setChromePath] = useState(settings.custom_chrome_path || "");
  const [closeBehavior, setCloseBehavior] = useState(
    settings.close_behavior || "ask"
  );
  const [dataRootInput, setDataRootInput] = useState(system?.dataRoot || "");
  const [backups, setBackups] = useState<string[]>([]);

  useEffect(() => {
    setEdgePath(settings.custom_edge_path || "");
    setChromePath(settings.custom_chrome_path || "");
    setCloseBehavior(settings.close_behavior || "ask");
    if (system?.dataRoot) setDataRootInput(system.dataRoot);
    void hubApi.listBackups().then(setBackups).catch(() => {});
  }, [settings, system]);

  const handleSaveBrowserSettings = async () => {
    try {
      await hubApi.updateSettings({
        custom_edge_path: edgePath.trim(),
        custom_chrome_path: chromePath.trim(),
        close_behavior: closeBehavior,
      });
      await loadBootstrap();
      notify("浏览器路径校验与系统设置已保存", "success");
    } catch (err) {
      notify(String(err), "error");
    }
  };

  const handleSwitchDataRoot = async () => {
    try {
      const updated = await hubApi.switchDataRoot(dataRootInput);
      await loadBootstrap();
      notify(`已切换本地数据根目录至: ${updated}`, "success");
    } catch (err) {
      notify(String(err), "error");
    }
  };

  const handleCreateBackup = async () => {
    try {
      const path = await hubApi.createBackup();
      const list = await hubApi.listBackups();
      setBackups(list);
      notify(`已生成脱敏备份文件: ${path}`, "success");
    } catch (err) {
      notify(String(err), "error");
    }
  };

  const handleRestoreBackup = async (filePath: string) => {
    try {
      const count = await hubApi.restoreBackup(filePath);
      await loadBootstrap();
      notify(`备份恢复完成，补入 ${count} 个缺失账号及管理配置`, "success");
    } catch (err) {
      notify(String(err), "error");
    }
  };

  const themeBtn = (mode: ThemeSetting, icon: React.ReactNode, label: string) => (
    <button
      type="button"
      onClick={() => void setThemeSetting(mode)}
      className={`px-3.5 py-2 rounded-[9px] border text-xs flex items-center gap-2 cursor-pointer transition-colors ${
        themeSetting === mode
          ? "bg-fx-primary text-[#FFFCF0] border-fx-primary font-semibold"
          : "bg-fx-bg2 text-fx-tx border-fx-border2 hover:bg-fx-hover"
      }`}
    >
      {icon}
      {label}
    </button>
  );

  return (
    <div className="flex-1 flex flex-col h-screen overflow-hidden fx-page-enter">
      <header className="h-14 px-6 border-b border-fx-border bg-fx-bg flex items-center justify-between shrink-0">
        <h1 className="text-[17px] font-bold text-fx-tx">软件设置与安全备份</h1>
        <Badge tone="success">
          Schema V{system?.schemaVersion ?? 1} · DPAPI{" "}
          {system?.dpapiReady ? "正常" : "异常"}
        </Badge>
      </header>

      <div className="flex-1 overflow-y-auto p-6 space-y-5 max-w-4xl">
        {/* Theme & Tray Settings */}
        <section className="p-5 rounded-[12px] bg-fx-card border border-fx-border space-y-4">
          <h2 className="text-sm font-semibold text-fx-tx">
            外观主题与系统托盘策略（Lexoki / Flexoki 规范）
          </h2>
          <div className="flex items-center gap-2.5 flex-wrap">
            {themeBtn("light", <Sun size={14} />, "浅色模式 (#FFFCF0)")}
            {themeBtn("dark", <Moon size={14} />, "深色模式 (#100F0F)")}
            {themeBtn("system", <Monitor size={14} />, "跟随系统主题")}
          </div>

          <div className="pt-2 border-t border-fx-border flex items-center justify-between gap-4 flex-wrap text-xs">
            <div>
              <div className="font-semibold text-fx-tx">点击右上角关闭按钮时</div>
              <div className="text-fx-tx2">
                支持最小化至系统托盘，或弹窗选择是否一并关闭受管浏览器窗口（开机自启动默认关闭）
              </div>
            </div>
            <select
              value={closeBehavior}
              onChange={(e) => setCloseBehavior(e.target.value)}
              className="h-8.5 px-3 rounded-[8px] bg-fx-bg2 border border-fx-border2 text-xs"
            >
              <option value="ask">每次弹窗询问退出方式</option>
              <option value="tray">直接最小化到系统托盘</option>
            </select>
          </div>
        </section>

        {/* Browser Paths */}
        <section className="p-5 rounded-[12px] bg-fx-card border border-fx-border space-y-3.5 text-xs">
          <h2 className="text-sm font-semibold text-fx-tx">
            本机正版浏览器检测与自定义路径校验
          </h2>
          <div>
            <label className="block font-semibold text-fx-tx2 mb-1">
              Microsoft Edge 路径（自动检测:{" "}
              <span className="font-mono">
                {system?.detectedEdgePath ?? "未检测到"}
              </span>
              ）
            </label>
            <input
              type="text"
              placeholder="留空则使用自动检测路径，或手动填写 msedge.exe 完整路径"
              value={edgePath}
              onChange={(e) => setEdgePath(e.target.value)}
              className="w-full h-8.5 px-2.5 rounded-[8px] bg-fx-bg2 border border-fx-border2 font-mono"
            />
          </div>

          <div>
            <label className="block font-semibold text-fx-tx2 mb-1">
              Google Chrome 路径（自动检测:{" "}
              <span className="font-mono">
                {system?.detectedChromePath ?? "未检测到"}
              </span>
              ）
            </label>
            <input
              type="text"
              placeholder="留空则使用自动检测路径，或手动填写 chrome.exe 完整路径"
              value={chromePath}
              onChange={(e) => setChromePath(e.target.value)}
              className="w-full h-8.5 px-2.5 rounded-[8px] bg-fx-bg2 border border-fx-border2 font-mono"
            />
          </div>

          <div className="flex justify-end">
            <Button
              variant="primary"
              size="sm"
              onClick={() => void handleSaveBrowserSettings()}
            >
              <Save size={13} />
              校验并保存浏览器/托盘设置
            </Button>
          </div>
        </section>

        {/* Isolated Directory Structure */}
        <section className="p-5 rounded-[12px] bg-fx-card border border-fx-border space-y-3.5 text-xs">
          <div className="flex items-center justify-between flex-wrap gap-2">
            <h2 className="text-sm font-semibold text-fx-tx flex items-center gap-2">
              <Database size={15} className="text-fx-accent" />
              本地隔离数据目录（包含 profiles / database / logs / backups / config）
            </h2>
            <div className="flex gap-1.5 flex-wrap">
              {(["profiles", "database", "logs", "backups", "config"] as const).map(
                (sub) => (
                  <Button
                    key={sub}
                    variant="secondary"
                    size="sm"
                    onClick={() => void hubApi.openDataRootDir(sub)}
                  >
                    <FolderOpen size={11} />
                    {sub}/
                  </Button>
                )
              )}
            </div>
          </div>

          <div className="flex items-center gap-2">
            <input
              type="text"
              value={dataRootInput}
              onChange={(e) => setDataRootInput(e.target.value)}
              className="flex-1 h-8.5 px-2.5 rounded-[8px] bg-fx-bg2 border border-fx-border2 font-mono"
            />
            <Button
              variant="secondary"
              size="sm"
              onClick={() => void handleSwitchDataRoot()}
            >
              切换根目录
            </Button>
          </div>
          <p className="text-fx-tx2">
            安全隔离约束：严禁指向用户日常浏览器的默认 User Data 目录，严禁读取或导入日常浏览器 Cookie。
          </p>
        </section>

        {/* Backup & Restore */}
        <section className="p-5 rounded-[12px] bg-fx-card border border-fx-border space-y-3.5 text-xs">
          <div className="flex items-center justify-between flex-wrap gap-2">
            <div>
              <h2 className="text-sm font-semibold text-fx-tx flex items-center gap-2">
                <ShieldCheck size={15} className="text-fx-success" />
                脱敏配置备份与恢复
              </h2>
              <p className="text-fx-tx2 mt-0.5">
                备份默认仅包含账号管理信息、平台、提示词和常规设置，不包含浏览器登录 Cookie 数据及代理密码。
              </p>
            </div>
            <Button variant="primary" size="sm" onClick={() => void handleCreateBackup()}>
              立即创建本地备份
            </Button>
          </div>

          {backups.length > 0 && (
            <div className="divide-y divide-fx-border border border-fx-border rounded-[9px] bg-fx-bg2 px-3">
              {backups.slice(0, 5).map((bk) => (
                <div
                  key={bk}
                  className="py-2 flex items-center justify-between gap-2"
                >
                  <span className="font-mono text-[11.5px] truncate">{bk}</span>
                  <Button
                    variant="secondary"
                    size="sm"
                    onClick={() => void handleRestoreBackup(bk)}
                  >
                    <RotateCcw size={11} />
                    从此备份恢复
                  </Button>
                </div>
              ))}
            </div>
          )}
        </section>
      </div>
    </div>
  );
}
