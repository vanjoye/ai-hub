import { create } from "zustand";
import { hubApi, isTauri } from "../api";
import {
  AccountDto,
  AccountRuntimeDto,
  DesktopClientDto,
  GroupDto,
  LaunchHistoryDto,
  NavKey,
  PlatformDto,
  PromptCategoryDto,
  PromptDto,
  ProxyConfigDto,
  SystemOverviewDto,
  TagDto,
  ThemeSetting,
  ViewMode,
} from "../types";

interface HubState {
  ready: boolean;
  activeNav: NavKey;
  platforms: PlatformDto[];
  desktopClients: DesktopClientDto[];
  accounts: AccountDto[];
  runtimeMap: Record<string, AccountRuntimeDto>;
  groups: GroupDto[];
  tags: TagDto[];
  proxies: ProxyConfigDto[];
  prompts: PromptDto[];
  promptCategories: PromptCategoryDto[];
  launchHistory: LaunchHistoryDto[];
  settings: Record<string, string>;
  system: SystemOverviewDto | null;

  themeSetting: ThemeSetting;
  sidebarCollapsed: boolean;
  hideEmptyPlatforms: boolean;
  viewMode: ViewMode;

  toast: { message: string; tone: "info" | "success" | "warning" | "error" } | null;
  exitModalOpen: boolean;
  editingAccount: AccountDto | null;
  accountModalOpen: boolean;
  defaultModalPlatformId: string;

  setNav: (nav: NavKey) => void;
  notify: (message: string, tone?: "info" | "success" | "warning" | "error") => void;
  clearToast: () => void;
  setExitModalOpen: (open: boolean) => void;
  openAddAccountModal: (platformId?: string) => void;
  openEditAccountModal: (acc: AccountDto) => void;
  closeAccountModal: () => void;

  loadBootstrap: () => Promise<void>;
  refreshRuntimes: () => Promise<void>;
  setThemeSetting: (mode: ThemeSetting) => Promise<void>;
  toggleSidebar: () => Promise<void>;
  setHideEmptyPlatforms: (hide: boolean) => Promise<void>;
  setViewMode: (mode: ViewMode) => Promise<void>;
  setDesktopClients: (clients: DesktopClientDto[]) => void;
}

export function applyResolvedTheme(mode: ThemeSetting) {
  const prefersDark =
    typeof window !== "undefined" &&
    window.matchMedia &&
    window.matchMedia("(prefers-color-scheme: dark)").matches;
  const effective = mode === "system" ? (prefersDark ? "dark" : "light") : mode;
  document.documentElement.setAttribute("data-theme", effective);
}

export const useHubStore = create<HubState>((set, get) => ({
  ready: false,
  activeNav: "workbench",
  platforms: [],
  desktopClients: [],
  accounts: [],
  runtimeMap: {},
  groups: [],
  tags: [],
  proxies: [],
  prompts: [],
  promptCategories: [],
  launchHistory: [],
  settings: {},
  system: null,

  themeSetting: "system",
  sidebarCollapsed: false,
  hideEmptyPlatforms: false,
  viewMode: "list",

  toast: null,
  exitModalOpen: false,
  editingAccount: null,
  accountModalOpen: false,
  defaultModalPlatformId: "chatgpt",

  setNav: (nav) => set({ activeNav: nav }),
  notify: (message, tone = "info") => set({ toast: { message, tone } }),
  clearToast: () => set({ toast: null }),
  setExitModalOpen: (open) => set({ exitModalOpen: open }),

  openAddAccountModal: (platformId) => {
    const nav = get().activeNav;
    const inferred =
      platformId ||
      (nav.startsWith("platform:") ? nav.replace("platform:", "") : "chatgpt");
    set({
      editingAccount: null,
      defaultModalPlatformId: inferred,
      accountModalOpen: true,
    });
  },

  openEditAccountModal: (acc) =>
    set({
      editingAccount: acc,
      defaultModalPlatformId: acc.platformId,
      accountModalOpen: true,
    }),

  closeAccountModal: () => set({ accountModalOpen: false, editingAccount: null }),

  loadBootstrap: async () => {
    if (!isTauri()) {
      applyResolvedTheme("light");
      set({ ready: true });
      return;
    }
    try {
      const data = await hubApi.getBootstrap();
      const rtMap: Record<string, AccountRuntimeDto> = {};
      for (const r of data.runtimes) rtMap[r.id] = r;

      const theme = (data.settings.theme as ThemeSetting) || "system";
      const collapsed = data.settings.sidebar_collapsed === "true";
      const hideEmpty = data.settings.hide_empty_platforms === "true";
      const vMode = (data.settings.view_mode as ViewMode) === "card" ? "card" : "list";

      applyResolvedTheme(theme);

      set({
        ready: true,
        platforms: data.platforms,
        desktopClients: data.desktopClients,
        accounts: data.accounts,
        runtimeMap: rtMap,
        groups: data.groups,
        tags: data.tags,
        proxies: data.proxies,
        prompts: data.prompts,
        promptCategories: data.promptCategories,
        launchHistory: data.launchHistory,
        settings: data.settings,
        system: data.system,
        themeSetting: theme,
        sidebarCollapsed: collapsed,
        hideEmptyPlatforms: hideEmpty,
        viewMode: vMode,
      });
    } catch (err) {
      set({
        ready: true,
        toast: { message: `初始化数据失败: ${String(err)}`, tone: "error" },
      });
    }
  },

  refreshRuntimes: async () => {
    if (!isTauri()) return;
    try {
      const list = await hubApi.pollRuntimes();
      const rtMap: Record<string, AccountRuntimeDto> = {};
      for (const r of list) rtMap[r.id] = r;
      set({ runtimeMap: rtMap });
    } catch {
      // ignore transient error
    }
  },

  setThemeSetting: async (mode) => {
    applyResolvedTheme(mode);
    set((s) => ({
      themeSetting: mode,
      settings: { ...s.settings, theme: mode },
    }));
    if (isTauri()) {
      await hubApi.updateSettings({ theme: mode });
    }
  },

  toggleSidebar: async () => {
    const next = !get().sidebarCollapsed;
    set((s) => ({
      sidebarCollapsed: next,
      settings: { ...s.settings, sidebar_collapsed: String(next) },
    }));
    if (isTauri()) {
      await hubApi.updateSettings({ sidebar_collapsed: String(next) });
    }
  },

  setHideEmptyPlatforms: async (hide) => {
    set((s) => ({
      hideEmptyPlatforms: hide,
      settings: { ...s.settings, hide_empty_platforms: String(hide) },
    }));
    if (isTauri()) {
      await hubApi.updateSettings({ hide_empty_platforms: String(hide) });
    }
  },

  setViewMode: async (mode) => {
    set((s) => ({
      viewMode: mode,
      settings: { ...s.settings, view_mode: mode },
    }));
    if (isTauri()) {
      await hubApi.updateSettings({ view_mode: mode });
    }
  },
  setDesktopClients: (clients) => set({ desktopClients: clients }),
}));
