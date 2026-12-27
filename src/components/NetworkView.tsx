import React, { useState } from "react";
import {
  AlertTriangle,
  Check,
  Edit3,
  Globe,
  Lock,
  Plus,
  RefreshCw,
  Trash2,
} from "lucide-react";
import { hubApi } from "../api";
import { useHubStore } from "../store/useHubStore";
import { IpTestResultDto, ProxyConfigDto, ProxyConfigInput } from "../types";
import { Badge, Button, Modal } from "./ui";

const EMPTY_PROXY: ProxyConfigInput = {
  name: "",
  proxyType: "http",
  host: "127.0.0.1",
  port: 7890,
  username: "",
  password: "",
  keepExistingPassword: true,
  notes: "",
};

export function NetworkView() {
  const { proxies, settings, loadBootstrap, notify } = useHubStore();

  const [modalOpen, setModalOpen] = useState(false);
  const [form, setForm] = useState<ProxyConfigInput>(EMPTY_PROXY);
  const [testingId, setTestingId] = useState<string | null>(null);
  const [lastBanner, setLastBanner] = useState<IpTestResultDto | null>(null);

  const [checkUrlInput, setCheckUrlInput] = useState(
    settings.ip_check_url || "https://ipwho.is/?lang=zh-CN"
  );

  const openNew = (port = 7890, ptype = "http") => {
    setForm({
      ...EMPTY_PROXY,
      name: `本地分流 ${port}`,
      proxyType: ptype,
      host: "127.0.0.1",
      port,
      keepExistingPassword: false,
    });
    setModalOpen(true);
  };

  const openEdit = (px: ProxyConfigDto) => {
    setForm({
      id: px.id,
      name: px.name,
      proxyType: px.proxyType,
      host: px.host,
      port: px.port,
      username: px.username,
      password: "",
      keepExistingPassword: true,
      notes: px.notes,
    });
    setModalOpen(true);
  };

  const handleSave = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await hubApi.saveProxyConfig(form);
      setModalOpen(false);
      await loadBootstrap();
      notify("代理配置已保存（密码字段如填写已通过 Windows DPAPI 加密保护）", "success");
    } catch (err) {
      notify(String(err), "error");
    }
  };

  const handleDelete = async (px: ProxyConfigDto) => {
    try {
      await hubApi.deleteProxyConfig(px.id);
      await loadBootstrap();
      notify(`已删除代理配置「${px.name}」`, "info");
    } catch (err) {
      notify(String(err), "error");
    }
  };

  const handleTestProxy = async (px: ProxyConfigDto) => {
    setTestingId(px.id);
    try {
      const res = await hubApi.testProxyConnectivity(px.id);
      setLastBanner(res);
      await loadBootstrap();
      notify(
        `「${px.name}」测试通过: ${res.ip} (${res.region} · ${res.latencyMs}ms)`,
        "success"
      );
    } catch (err) {
      notify(String(err), "error");
    } finally {
      setTestingId(null);
    }
  };

  const handleSaveCheckUrl = async () => {
    try {
      await hubApi.updateSettings({ ip_check_url: checkUrlInput.trim() });
      await loadBootstrap();
      notify("已更新第三方 IP 检测服务地址", "success");
    } catch (err) {
      notify(String(err), "error");
    }
  };

  const inputCls =
    "w-full h-8.5 px-2.5 rounded-[8px] bg-fx-bg2 border border-fx-border2 text-xs text-fx-tx focus:outline-none focus:border-fx-primary";

  return (
    <div className="flex-1 flex flex-col h-screen overflow-hidden fx-page-enter">
      <header className="h-14 px-6 border-b border-fx-border bg-fx-bg flex items-center justify-between shrink-0">
        <div className="flex items-center gap-3">
          <h1 className="text-[17px] font-bold text-fx-tx">独立网络与代理管理</h1>
          <Badge tone="neutral">{proxies.length} 个配置</Badge>
        </div>
        <div className="flex items-center gap-2">
          <Button variant="secondary" size="sm" onClick={() => openNew(7893, "http")}>
            + 快速添加本地端口
          </Button>
          <Button variant="primary" size="md" onClick={() => openNew(7890, "http")}>
            <Plus size={15} />
            新建网络配置
          </Button>
        </div>
      </header>

      <div className="flex-1 overflow-y-auto p-6 space-y-5">
        {/* IP Check Service Disclosure & Custom Endpoint */}
        <div className="p-4 rounded-[12px] bg-fx-card border border-fx-border space-y-2.5">
          <div className="flex items-center justify-between flex-wrap gap-2">
            <div className="text-[13.5px] font-semibold text-fx-tx flex items-center gap-2">
              <Globe size={15} className="text-fx-primary" />
              手动出口 IP 检测服务设置
            </div>
            <span className="text-[11.5px] text-fx-tx2">
              仅在用户点击「检测 IP」时主动请求，绝不在后台静默发包，绝不修改 Windows 全局系统代理
            </span>
          </div>
          <div className="flex items-center gap-2 flex-wrap">
            <input
              type="url"
              value={checkUrlInput}
              onChange={(e) => setCheckUrlInput(e.target.value)}
              className="flex-1 min-w-[260px] h-8 px-2.5 rounded-[8px] bg-fx-bg2 border border-fx-border2 font-mono text-xs"
              placeholder="https://ipwho.is/?lang=zh-CN"
            />
            <Button
              variant="secondary"
              size="sm"
              onClick={() => setCheckUrlInput("https://ipwho.is/?lang=zh-CN")}
            >
              ipwho.is (默认)
            </Button>
            <Button
              variant="secondary"
              size="sm"
              onClick={() => setCheckUrlInput("https://api.ip.sb/geoip")}
            >
              api.ip.sb
            </Button>
            <Button variant="primary" size="sm" onClick={() => void handleSaveCheckUrl()}>
              保存检测地址
            </Button>
          </div>
          <p className="text-[11.5px] text-fx-tx2">
            说明：后台代理连通性检测仅代表管理器通过对应端口探测第三方接口的结果；真实网页流量是否全部经过指定代理，请以启动独立浏览器后实际访问为准。检测失败时将明确提示异常，绝不静默切换为直连。
          </p>
        </div>

        {lastBanner && (
          <div className="p-3.5 rounded-[11px] bg-fx-success/10 border border-fx-success/30 text-xs space-y-1">
            <div className="font-semibold text-fx-success">
              最新检测结果：{lastBanner.channelSummary} → 出口 IP{" "}
              <span className="font-mono">{lastBanner.ip}</span> ({lastBanner.region}{" "}
              {lastBanner.isp ? `· ${lastBanner.isp}` : ""} · {lastBanner.latencyMs}ms)
            </div>
            <div className="text-fx-tx2">{lastBanner.scopeNotice}</div>
          </div>
        )}

        {/* Proxy Cards */}
        <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-4">
          {proxies.map((px) => (
            <div
              key={px.id}
              className="p-4 rounded-[12px] bg-fx-card border border-fx-border shadow-sm flex flex-col gap-3"
            >
              <div className="flex items-start justify-between gap-2">
                <div>
                  <div className="font-semibold text-[14.5px] text-fx-tx">
                    {px.name}
                  </div>
                  <div className="font-mono text-xs text-fx-tx2 mt-0.5">
                    {px.proxyType === "direct"
                      ? "DIRECT (直连)"
                      : `${px.proxyType.toUpperCase()}://${px.host}:${px.port}`}
                  </div>
                </div>
                <Badge tone="primary">{px.proxyType.toUpperCase()}</Badge>
              </div>

              {px.browserAuthUnsupported && (
                <div className="p-2 rounded-[8px] bg-fx-warning/15 text-fx-warning text-[11.5px] flex items-start gap-1.5">
                  <AlertTriangle size={13} className="shrink-0 mt-0.5" />
                  <span>
                    含认证凭证（密码已由 DPAPI 加密保管；浏览器直传暂不支持认证代理，不会将密码拼入启动参数）
                  </span>
                </div>
              )}

              <div className="p-2.5 rounded-[9px] bg-fx-bg2 border border-fx-border space-y-1 text-xs">
                <div className="flex justify-between">
                  <span className="text-fx-tx2">最近后台检测 IP</span>
                  <span className="font-mono">
                    {px.lastIp ? px.lastIp : "尚未检测"}
                  </span>
                </div>
                <div className="flex justify-between">
                  <span className="text-fx-tx2">地区 / 延迟</span>
                  <span>
                    {px.lastRegion || "—"}
                    {px.lastLatencyMs !== null ? ` · ${px.lastLatencyMs}ms` : ""}
                  </span>
                </div>
                {px.notes && (
                  <div className="text-fx-tx2 truncate pt-0.5">备注: {px.notes}</div>
                )}
              </div>

              <div className="flex items-center justify-between pt-1 mt-auto">
                <Button
                  variant="accent"
                  size="sm"
                  disabled={testingId === px.id}
                  onClick={() => void handleTestProxy(px)}
                >
                  <RefreshCw
                    size={12}
                    className={testingId === px.id ? "animate-spin" : ""}
                  />
                  {testingId === px.id ? "检测中..." : "手动检测 IP"}
                </Button>
                <div className="flex items-center gap-1">
                  <Button
                    variant="ghost"
                    size="icon"
                    onClick={() => openEdit(px)}
                    title="编辑配置"
                  >
                    <Edit3 size={14} />
                  </Button>
                  <Button
                    variant="ghost"
                    size="icon"
                    onClick={() => void handleDelete(px)}
                    title="删除配置"
                  >
                    <Trash2 size={14} className="text-fx-danger" />
                  </Button>
                </div>
              </div>
            </div>
          ))}
        </div>
      </div>

      {/* Add / Edit Proxy Modal */}
      <Modal
        open={modalOpen}
        onClose={() => setModalOpen(false)}
        title={form.id ? "编辑代理配置" : "新增代理分流配置"}
        maxWidth="max-w-lg"
      >
        <form onSubmit={(e) => void handleSave(e)}>
          <div className="p-5 space-y-3.5">
            <div className="grid grid-cols-2 gap-3">
              <div>
                <label className="block text-xs font-semibold text-fx-tx2 mb-1">
                  配置名称 *
                </label>
                <input
                  required
                  type="text"
                  placeholder="例如：日本01 / 本地7891"
                  className={inputCls}
                  value={form.name}
                  onChange={(e) => setForm({ ...form, name: e.target.value })}
                />
              </div>

              <div>
                <label className="block text-xs font-semibold text-fx-tx2 mb-1">
                  代理类型 *
                </label>
                <select
                  className={inputCls}
                  value={form.proxyType}
                  onChange={(e) => setForm({ ...form, proxyType: e.target.value })}
                >
                  <option value="http">HTTP 代理</option>
                  <option value="https">HTTPS 代理</option>
                  <option value="socks5">SOCKS5 代理</option>
                  <option value="direct">直连</option>
                </select>
              </div>

              {form.proxyType !== "direct" && (
                <>
                  <div>
                    <label className="block text-xs font-semibold text-fx-tx2 mb-1">
                      主机地址 *
                    </label>
                    <input
                      required
                      type="text"
                      className={`${inputCls} font-mono`}
                      placeholder="127.0.0.1"
                      value={form.host}
                      onChange={(e) => setForm({ ...form, host: e.target.value })}
                    />
                  </div>

                  <div>
                    <label className="block text-xs font-semibold text-fx-tx2 mb-1">
                      端口 *
                    </label>
                    <input
                      required
                      type="number"
                      min={1}
                      max={65535}
                      className={`${inputCls} font-mono`}
                      value={form.port}
                      onChange={(e) =>
                        setForm({ ...form, port: Number(e.target.value) })
                      }
                    />
                  </div>

                  <div>
                    <label className="block text-xs font-semibold text-fx-tx2 mb-1">
                      用户名（可选，无认证留空）
                    </label>
                    <input
                      type="text"
                      className={inputCls}
                      placeholder="建议优先使用本地无认证分流端口"
                      value={form.username}
                      onChange={(e) =>
                        setForm({ ...form, username: e.target.value })
                      }
                    />
                  </div>

                  <div>
                    <label className="block text-xs font-semibold text-fx-tx2 mb-1 flex items-center gap-1">
                      <Lock size={11} /> 密码（可选，DPAPI 加密保存）
                    </label>
                    <input
                      type="password"
                      className={inputCls}
                      placeholder={
                        form.id && form.keepExistingPassword
                          ? "留空保持原加密密码"
                          : "无密码请留空"
                      }
                      value={form.password}
                      onChange={(e) =>
                        setForm({
                          ...form,
                          password: e.target.value,
                          keepExistingPassword: false,
                        })
                      }
                    />
                  </div>
                </>
              )}

              <div className="col-span-2">
                <label className="block text-xs font-semibold text-fx-tx2 mb-1">
                  备注
                </label>
                <input
                  type="text"
                  className={inputCls}
                  placeholder="例如：Clash 多端口分流 - 美区节点"
                  value={form.notes}
                  onChange={(e) => setForm({ ...form, notes: e.target.value })}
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
              保存配置
            </Button>
          </div>
        </form>
      </Modal>
    </div>
  );
}
