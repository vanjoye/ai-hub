export type ThemeSetting = "light" | "dark" | "system";
export type ViewMode = "list" | "card";
export type NavKey =
  | "workbench"
  | "all"
  | "favorites"
  | "recent"
  | "platforms"
  | "network"
  | "prompts"
  | "archived"
  | "settings"
  | `platform:${string}`;

export interface PlatformDto {
  platformId: string;
  platformName: string;
  officialUrl: string;
  icon: string;
  color: string;
  category: string;
  sortOrder: number;
  enabled: boolean;
  isBuiltin: boolean;
  notes: string;
}

export interface PlatformInput {
  platformId?: string;
  platformName: string;
  officialUrl: string;
  icon: string;
  color: string;
  category: string;
  sortOrder?: number;
  enabled: boolean;
  notes: string;
}

export interface GroupDto {
  id: string;
  name: string;
  color: string;
  sortOrder: number;
}

export interface TagDto {
  id: string;
  name: string;
  color: string;
}

export interface ProxyConfigDto {
  id: string;
  name: string;
  proxyType: "direct" | "http" | "https" | "socks5" | string;
  host: string;
  port: number;
  username: string;
  hasPassword: boolean;
  browserAuthUnsupported: boolean;
  notes: string;
  lastIp: string;
  lastRegion: string;
  lastLatencyMs: number | null;
  lastCheckedAt: string;
  sortOrder: number;
}

export interface ProxyConfigInput {
  id?: string;
  name: string;
  proxyType: string;
  host: string;
  port: number;
  username: string;
  password: string;
  keepExistingPassword: boolean;
  notes: string;
}

export interface SubscriptionDto {
  planType: string;
  startDate: string;
  expireDate: string;
  customResetTime: string;
  daysRemaining: number | null;
}

export interface UsageSnapshot {
  providerId: string;
  statusCode: "known" | "unknown" | "unsupported" | "manual_needed" | string;
  displayText: string;
  recordedAt: string;
}

export type LaunchMode =
  | "desktop_client"
  | "browser_isolated"
  | "browser_app"
  | "default_browser"
  | "custom_exe";

export interface DesktopClientDto {
  platformId: string;
  clientName: string;
  installStatus: "detected" | "manual" | "not_detected" | string;
  launchKind: "exe" | "aumid" | "none" | string;
  exePath: string;
  appId: string;
  detectionSource: string;
  manualOverride: boolean;
  multiInstanceSupported: boolean;
  isRunning: boolean;
  lastCheckedAt: string;
}

export interface AccountDto {
  id: string;
  platformId: string;
  platformName: string;
  platformIcon: string;
  platformColor: string;
  nickname: string;
  notes: string;
  email: string;
  groupId: string;
  groupName: string;
  tags: TagDto[];
  launchMode: LaunchMode | string;
  customExePath: string;
  browser: "edge" | "chrome" | string;
  windowMode: "standard" | "app" | string;
  networkMode: "system" | "direct" | "proxy" | string;
  proxyConfigId: string;
  networkLabel: string;
  proxyAuthUnsupported: boolean;
  customUrl: string;
  effectiveUrl: string;
  isFavorite: boolean;
  isPinned: boolean;
  isArchived: boolean;
  sortOrder: number;
  profileUuid: string;
  subscription: SubscriptionDto;
  usage: UsageSnapshot;
  lastLaunchedAt: string;
  createdAt: string;
}

export interface AccountInput {
  id?: string;
  platformId: string;
  nickname: string;
  notes: string;
  email: string;
  groupId: string;
  tagNames: string[];
  planType: string;
  startDate: string;
  expireDate: string;
  customResetTime: string;
  quotaStatus: string;
  quotaText: string;
  launchMode: LaunchMode | string;
  customExePath: string;
  browser: string;
  windowMode: string;
  networkMode: string;
  proxyConfigId: string;
  customUrl: string;
  isFavorite: boolean;
  isPinned: boolean;
}

export interface AccountRuntimeDto {
  id: string;
  isRunning: boolean;
  profileDir: string;
  profileInitialized: boolean;
}

export interface PromptCategoryDto {
  id: string;
  name: string;
  sortOrder: number;
  isBuiltin: boolean;
}

export interface PromptDto {
  id: string;
  categoryId: string;
  categoryName: string;
  title: string;
  content: string;
  tags: string[];
  isFavorite: boolean;
  updatedAt: string;
}

export interface PromptInput {
  id?: string;
  categoryId: string;
  title: string;
  content: string;
  tags: string[];
  isFavorite: boolean;
}

export interface LaunchHistoryDto {
  id: string;
  accountId: string;
  accountNickname: string;
  platformName: string;
  browser: string;
  windowMode: string;
  networkLabel: string;
  actionType: string;
  launchedAt: string;
}

export interface SystemOverviewDto {
  detectedEdgePath: string | null;
  detectedChromePath: string | null;
  effectiveEdgePath: string | null;
  effectiveChromePath: string | null;
  dataRoot: string;
  dpapiReady: boolean;
  schemaVersion: number;
}

export interface IpTestResultDto {
  ip: string;
  region: string;
  isp: string;
  latencyMs: number;
  checkServiceUrl: string;
  channelSummary: string;
  scopeNotice: string;
}

export interface LaunchActionResultDto {
  action: "activated_existing" | "launched_new" | string;
  launchedAt: string;
  message: string;
}

export interface BootstrapBundleDto {
  platforms: PlatformDto[];
  desktopClients: DesktopClientDto[];
  accounts: AccountDto[];
  runtimes: AccountRuntimeDto[];
  groups: GroupDto[];
  tags: TagDto[];
  proxies: ProxyConfigDto[];
  prompts: PromptDto[];
  promptCategories: PromptCategoryDto[];
  launchHistory: LaunchHistoryDto[];
  settings: Record<string, string>;
  system: SystemOverviewDto;
}
