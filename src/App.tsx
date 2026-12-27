import { useEffect } from "react";
import { listen } from "@tauri-apps/api/event";
import { Minimize2, LogOut, Power } from "lucide-react";
import { hubApi, isTauri } from "./api";
import { AccountListView } from "./components/AccountListView";
import { AccountModal } from "./components/AccountModal";
import { NetworkView } from "./components/NetworkView";
import {
  PlatformsManagerView,
  SettingsView,
} from "./components/PlatformsAndSettingsView";
import { PromptsView } from "./components/PromptsView";
import { Sidebar } from "./components/Sidebar";
import { Button, Modal } from "./components/ui";
import { WorkbenchView } from "./components/WorkbenchView";
import { applyResolvedTheme, useHubStore } from "./store/useHubStore";

export default function App() {
  const {
    activeNav,
    themeSetting,
    toast,
    clearToast,
    exitModalOpen,
    setExitModalOpen,
    loadBootstrap,
    refreshRuntimes,
  } = useHubStore();

  useEffect(() => {
    void loadBootstrap();
  }, [loadBootstrap]);

  // Follow OS prefers-color-scheme dynamically when themeSetting === "system"
  useEffect(() => {
    if (!window.matchMedia) return;
    const mq = window.matchMedia("(prefers-color-scheme: dark)");
    const handler = () => {
      if (useHubStore.getState().themeSetting === "system") {
        applyResolvedTheme("system");
      }
    };
    mq.addEventListener("change", handler);
    return () => mq.removeEventListener("change", handler);
  }, [themeSetting]);

  // Low-frequency runtime status refresh (6s, skipped when window hidden — Section 14 <1% idle CPU)
  useEffect(() => {
    const timer = window.setInterval(() => {
      if (!document.hidden) {
        void refreshRuntimes();
      }
    }, 6000);
    return () => window.clearInterval(timer);
  }, [refreshRuntimes]);

  // Listen to native Tauri Tray & Close events
  useEffect(() => {
    if (!isTauri()) return;
    const unlistenExit = listen("app://exit-requested", () => {
      setExitModalOpen(true);
    });
    const unlistenRefresh = listen("app://refresh-data", () => {
      void loadBootstrap();
    });
    return () => {
      void unlistenExit.then((fn) => fn());
      void unlistenRefresh.then((fn) => fn());
    };
  }, [loadBootstrap, setExitModalOpen]);

  useEffect(() => {
    if (!toast) return;
    const t = window.setTimeout(() => clearToast(), 3800);
    return () => window.clearTimeout(t);
  }, [toast, clearToast]);

  const renderActiveView = () => {
    if (activeNav === "workbench") return <WorkbenchView />;
    if (activeNav === "platforms") return <PlatformsManagerView />;
    if (activeNav === "network") return <NetworkView />;
    if (activeNav === "prompts") return <PromptsView />;
    if (activeNav === "settings") return <SettingsView />;
    return <AccountListView />;
  };

  return (
    <div className="flex h-screen w-screen overflow-hidden bg-fx-bg text-fx-tx">
      <Sidebar />
      {renderActiveView()}
      <AccountModal />

      {/* Exit Choice Modal (Section 13) */}
      <Modal
        open={exitModalOpen}
        onClose={() => setExitModalOpen(false)}
        title="退出或最小化 AI Hub · 智匣"
        maxWidth="max-w-md"
      >
        <div className="p-5 space-y-3 text-[13px]">
          <p className="text-fx-tx2">
            请选择退出软件时的处理方式（可在「设置」中调整默认关闭行为）：
          </p>
          <div className="space-y-2 pt-1">
            <Button
              variant="secondary"
              className="w-full justify-start h-10"
              onClick={() => {
                setExitModalOpen(false);
                void hubApi.executeExit("tray");
              }}
            >
              <Minimize2 size={14} className="text-fx-primary" />
              最小化到系统托盘（后台零打扰待命）
            </Button>
            <Button
              variant="secondary"
              className="w-full justify-start h-10"
              onClick={() => {
                setExitModalOpen(false);
                void hubApi.executeExit("exit_only");
              }}
            >
              <LogOut size={14} className="text-fx-accent" />
              仅退出管理器（保留已打开的 AI 浏览器窗口）
            </Button>
            <Button
              variant="danger"
              className="w-full justify-start h-10"
              onClick={() => {
                setExitModalOpen(false);
                void hubApi.executeExit("exit_close_browsers");
              }}
            >
              <Power size={14} />
              关闭本软件管理的浏览器窗口后退出
            </Button>
          </div>
        </div>
      </Modal>

      {/* Toast Notification */}
      {toast && (
        <div
          className={`fixed bottom-5 right-6 z-50 max-w-md px-4 py-2.5 rounded-[10px] shadow-lg border text-[13px] font-medium fx-page-enter ${
            toast.tone === "error"
              ? "bg-fx-danger text-[#FFFCF0] border-transparent"
              : toast.tone === "warning"
              ? "bg-fx-warning text-[#FFFCF0] border-transparent"
              : toast.tone === "success"
              ? "bg-fx-success text-[#FFFCF0] border-transparent"
              : "bg-fx-tx text-fx-bg border-transparent"
          }`}
        >
          {toast.message}
        </div>
      )}
    </div>
  );
}
