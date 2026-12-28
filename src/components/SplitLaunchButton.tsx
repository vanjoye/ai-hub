import React, { useEffect, useRef, useState } from "react";
import {
  ChevronDown,
  ExternalLink,
  FolderOpen,
  Globe,
  Monitor,
  Play,
  Sliders,
} from "lucide-react";
import { AccountDto } from "../types";
import { Badge, cn } from "./ui";

export function getLaunchModeBadge(acc: AccountDto): {
  label: string;
  tone: "neutral" | "primary" | "accent" | "purple" | "success" | "warning";
} {
  switch (acc.launchMode) {
    case "desktop_client":
      return { label: "桌面版", tone: "accent" };
    case "browser_app":
      return { label: "App", tone: "purple" };
    case "default_browser":
      return { label: "网页版", tone: "warning" };
    case "custom_exe":
      return { label: "自定义", tone: "neutral" };
    default:
      return {
        label: acc.browser === "chrome" ? "Chrome" : "Edge",
        tone: "primary",
      };
  }
}

export function LaunchModeBadge({ acc }: { acc: AccountDto }) {
  const { label, tone } = getLaunchModeBadge(acc);
  return <Badge tone={tone}>{label}</Badge>;
}

export function SplitLaunchButton({
  acc,
  isRunning,
  onDefaultLaunch,
  onTempLaunch,
  onOpenDefaultSettings,
  primaryLabel,
}: {
  acc: AccountDto;
  isRunning: boolean;
  onDefaultLaunch: (acc: AccountDto) => void;
  onTempLaunch: (acc: AccountDto, tempMode: string, tempBrowser?: string) => void;
  onOpenDefaultSettings: (acc: AccountDto) => void;
  primaryLabel?: string;
}) {
  const [open, setOpen] = useState(false);
  const ref = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!open) return;
    const onDown = (e: MouseEvent) => {
      if (ref.current && !ref.current.contains(e.target as Node)) {
        setOpen(false);
      }
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") setOpen(false);
    };
    document.addEventListener("mousedown", onDown);
    document.addEventListener("keydown", onKey);
    return () => {
      document.removeEventListener("mousedown", onDown);
      document.removeEventListener("keydown", onKey);
    };
  }, [open]);

  const baseColor = isRunning
    ? "bg-fx-accent text-[#FFFCF0]"
    : "bg-fx-primary text-[#FFFCF0]";

  const itemCls =
    "w-full px-3 py-1.5 text-left flex items-center gap-2 text-fx-tx hover:bg-fx-hover transition-colors cursor-pointer";

  return (
    <div ref={ref} className="relative inline-flex rounded-[8px] shadow-sm">
      <button
        type="button"
        onClick={() => onDefaultLaunch(acc)}
        className={cn(
          baseColor,
          "h-7 px-2.5 text-xs font-medium rounded-l-[8px] inline-flex items-center gap-1.5 hover:opacity-90 transition-opacity cursor-pointer whitespace-nowrap"
        )}
      >
        {isRunning ? <ExternalLink size={12} /> : <Play size={12} />}
        <span>{primaryLabel ?? (isRunning ? "切换" : "打开")}</span>
      </button>
      <button
        type="button"
        aria-label="选择临时启动方式"
        onClick={() => setOpen((o) => !o)}
        className={cn(
          baseColor,
          "h-7 px-1.5 rounded-r-[8px] border-l border-[#FFFCF0]/25 inline-flex items-center justify-center hover:opacity-90 transition-opacity cursor-pointer"
        )}
      >
        <ChevronDown size={12} />
      </button>

      {open && (
        <div className="absolute right-0 top-full mt-1.5 w-52 z-40 bg-fx-card border border-fx-border2 rounded-[10px] shadow-lg py-1.5 text-[12.5px] fx-page-enter">
          <div className="px-3 py-1 text-[11px] text-fx-tx3">
            临时启动（不改默认设置）
          </div>
          <button
            type="button"
            className={itemCls}
            onClick={() => {
              setOpen(false);
              onTempLaunch(acc, "desktop_client");
            }}
          >
            <Monitor size={13} className="text-fx-accent" />
            使用桌面客户端打开
          </button>
          <button
            type="button"
            className={itemCls}
            onClick={() => {
              setOpen(false);
              onTempLaunch(acc, "browser_isolated", "edge");
            }}
          >
            <Globe size={13} className="text-fx-primary" />
            使用 Edge 独立窗口打开
          </button>
          <button
            type="button"
            className={itemCls}
            onClick={() => {
              setOpen(false);
              onTempLaunch(acc, "browser_isolated", "chrome");
            }}
          >
            <Globe size={13} className="text-fx-primary" />
            使用 Chrome 独立窗口打开
          </button>
          <button
            type="button"
            className={itemCls}
            onClick={() => {
              setOpen(false);
              onTempLaunch(acc, "browser_app");
            }}
          >
            <Monitor size={13} className="text-fx-purple" />
            使用 App 应用窗口打开
          </button>
          <button
            type="button"
            className={itemCls}
            onClick={() => {
              setOpen(false);
              onTempLaunch(acc, "default_browser");
            }}
          >
            <ExternalLink size={13} className="text-fx-warning" />
            使用默认浏览器打开
          </button>
          <button
            type="button"
            className={itemCls}
            onClick={() => {
              setOpen(false);
              onTempLaunch(acc, "custom_exe");
            }}
          >
            <FolderOpen size={13} className="text-fx-tx2" />
            使用自定义程序打开
          </button>
          <div className="my-1 border-t border-fx-border" />
          <button
            type="button"
            className={itemCls}
            onClick={() => {
              setOpen(false);
              onOpenDefaultSettings(acc);
            }}
          >
            <Sliders size={13} className="text-fx-tx2" />
            设置默认启动方式
          </button>
        </div>
      )}
    </div>
  );
}
