import { invoke } from "@tauri-apps/api/core";
import {
  AccountDto,
  AccountInput,
  AccountRuntimeDto,
  BootstrapBundleDto,
  DesktopClientDto,
  GroupDto,
  IpTestResultDto,
  LaunchActionResultDto,
  PlatformDto,
  PlatformInput,
  PromptCategoryDto,
  PromptDto,
  PromptInput,
  ProxyConfigDto,
  ProxyConfigInput,
  SystemOverviewDto,
} from "./types";

declare global {
  interface Window {
    __TAURI_INTERNALS__?: unknown;
  }
}

export function isTauri(): boolean {
  return typeof window !== "undefined" && Boolean(window.__TAURI_INTERNALS__);
}

export const hubApi = {
  getBootstrap: () => invoke<BootstrapBundleDto>("get_bootstrap_bundle"),
  pollRuntimes: () => invoke<AccountRuntimeDto[]>("poll_runtime_statuses"),

  savePlatform: (input: PlatformInput) => invoke<PlatformDto[]>("save_platform", { input }),
  removeCustomPlatform: (platformId: string) =>
    invoke<PlatformDto[]>("remove_custom_platform", { platformId }),

  createGroup: (name: string, color: string) =>
    invoke<GroupDto[]>("create_account_group", { name, color }),

  saveAccount: (input: AccountInput) => invoke<AccountDto>("save_account", { input }),
  toggleFavorite: (id: string, favorite: boolean) =>
    invoke<void>("toggle_account_favorite", { id, favorite }),
  togglePinned: (id: string, pinned: boolean) =>
    invoke<void>("toggle_account_pinned", { id, pinned }),
  setArchiveState: (ids: string[], archived: boolean) =>
    invoke<void>("set_accounts_archive_state", { ids, archived }),
  changeAccountNetwork: (id: string, networkMode: string, proxyConfigId: string) =>
    invoke<[AccountDto, boolean]>("change_account_network", {
      id,
      networkMode,
      proxyConfigId,
    }),
  reorderAccounts: (orderedIds: string[]) =>
    invoke<void>("update_accounts_order", { orderedIds }),
  removeAccount: (id: string, deleteBrowserData: boolean) =>
    invoke<void>("remove_account", { id, deleteBrowserData }),

  openAccountBrowser: (
    id: string,
    forceNewWindow = false,
    overrideMode?: "standard" | "app"
  ) =>
    invoke<LaunchActionResultDto>("open_account_browser", {
      id,
      forceNewWindow,
      overrideMode: overrideMode ?? null,
    }),
  launchAccountWithMode: (
    id: string,
    tempMode?: string,
    tempBrowser?: string,
    forceNewWindow = false
  ) =>
    invoke<LaunchActionResultDto>("launch_account_with_mode", {
      id,
      tempMode: tempMode ?? null,
      tempBrowser: tempBrowser ?? null,
      forceNewWindow,
    }),
  setAccountDefaultLaunchMode: (
    id: string,
    launchMode: string,
    customExePath?: string
  ) =>
    invoke<AccountDto>("set_account_default_launch_mode", {
      id,
      launchMode,
      customExePath: customExePath ?? null,
    }),
  detectDesktopClients: () => invoke<DesktopClientDto[]>("detect_desktop_clients"),
  setManualDesktopClient: (platformId: string, exePath: string) =>
    invoke<DesktopClientDto[]>("set_manual_desktop_client", { platformId, exePath }),
  clearManualDesktopClient: (platformId: string) =>
    invoke<DesktopClientDto[]>("clear_manual_desktop_client", { platformId }),
  testDesktopClientLaunch: (platformId: string) =>
    invoke<LaunchActionResultDto>("test_desktop_client_launch", { platformId }),
  testCustomExeLaunch: (exePath: string) =>
    invoke<LaunchActionResultDto>("test_custom_exe_launch", { exePath }),
  pickLocalExe: (title?: string) =>
    invoke<string | null>("pick_local_exe_cmd", { title: title ?? null }),
  activateAccountWindow: (id: string) => invoke<boolean>("activate_account_window", { id }),
  closeAccountBrowser: (id: string) => invoke<boolean>("close_account_browser", { id }),
  closeAllBrowsers: () => invoke<number>("close_all_browsers"),
  tileWindows: (accountIds: string[], layout: "columns" | "grid") =>
    invoke<number>("tile_account_windows", { accountIds, layout }),
  createDesktopShortcut: (id: string) => invoke<string>("create_desktop_shortcut_cmd", { id }),
  openAccountProfileDir: (id: string) => invoke<void>("open_account_profile_dir", { id }),
  openDataRootDir: (subFolder?: string) =>
    invoke<void>("open_data_root_dir", { subFolder: subFolder ?? null }),

  saveProxyConfig: (input: ProxyConfigInput) =>
    invoke<ProxyConfigDto[]>("save_proxy_config", { input }),
  deleteProxyConfig: (id: string) => invoke<ProxyConfigDto[]>("delete_proxy_config", { id }),
  testProxyConnectivity: (proxyId: string) =>
    invoke<IpTestResultDto>("test_proxy_connectivity", { proxyId }),
  testAccountIp: (accountId: string) =>
    invoke<IpTestResultDto>("test_account_ip", { accountId }),

  createPromptCategory: (name: string) =>
    invoke<PromptCategoryDto[]>("create_prompt_category_cmd", { name }),
  savePrompt: (input: PromptInput) => invoke<PromptDto[]>("save_prompt_cmd", { input }),
  deletePrompt: (id: string) => invoke<PromptDto[]>("delete_prompt_cmd", { id }),
  importPromptsJson: (rawJson: string) =>
    invoke<PromptDto[]>("import_prompts_json", { rawJson }),

  updateSettings: (updates: Record<string, string>) =>
    invoke<SystemOverviewDto>("update_app_settings", { updates }),
  switchDataRoot: (newRoot: string) => invoke<string>("switch_data_root", { newRoot }),

  createBackup: () => invoke<string>("create_backup_cmd"),
  listBackups: () => invoke<string[]>("list_backups_cmd"),
  restoreBackup: (filePath: string) => invoke<number>("restore_backup_cmd", { filePath }),

  executeExit: (mode: "tray" | "exit_only" | "exit_close_browsers") =>
    invoke<void>("execute_app_exit", { mode }),
};
