import React, { useEffect, useRef } from "react";
import { clsx, type ClassValue } from "clsx";
import { twMerge } from "tailwind-merge";
import { X } from "lucide-react";

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs));
}

export interface ButtonProps extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: "primary" | "secondary" | "ghost" | "danger" | "accent";
  size?: "sm" | "md" | "icon";
}

export function Button({
  className,
  variant = "secondary",
  size = "md",
  ...props
}: ButtonProps) {
  const variants: Record<string, string> = {
    primary:
      "bg-fx-primary text-[#FFFCF0] border-transparent hover:opacity-90 font-medium shadow-sm",
    accent:
      "bg-fx-accent text-[#FFFCF0] border-transparent hover:opacity-90 font-medium shadow-sm",
    secondary:
      "bg-fx-bg2 text-fx-tx border border-fx-border2 hover:bg-fx-hover",
    ghost:
      "bg-transparent text-fx-tx2 border border-transparent hover:bg-fx-hover hover:text-fx-tx",
    danger:
      "bg-fx-danger text-[#FFFCF0] border-transparent hover:opacity-90 font-medium",
  };
  const sizes: Record<string, string> = {
    sm: "h-7 px-2.5 text-xs rounded-[8px] gap-1.5",
    md: "h-8.5 px-3.5 py-1.5 text-[13px] rounded-[9px] gap-1.5",
    icon: "h-7 w-7 rounded-[8px] p-0 justify-center",
  };
  return (
    <button
      className={cn(
        "inline-flex items-center justify-center transition-colors duration-fx cursor-pointer disabled:opacity-45 disabled:cursor-not-allowed whitespace-nowrap focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-fx-primary",
        variants[variant],
        sizes[size],
        className
      )}
      {...props}
    />
  );
}

export function Badge({
  children,
  tone = "neutral",
  className,
}: {
  children: React.ReactNode;
  tone?: "neutral" | "success" | "warning" | "danger" | "primary" | "accent" | "purple";
  className?: string;
}) {
  const tones: Record<string, string> = {
    neutral: "bg-fx-bg2 text-fx-tx2 border-fx-border",
    success: "bg-fx-success/15 text-fx-success border-fx-success/25",
    warning: "bg-fx-warning/15 text-fx-warning border-fx-warning/25",
    danger: "bg-fx-danger/15 text-fx-danger border-fx-danger/25",
    primary: "bg-fx-primary/15 text-fx-primary border-fx-primary/25",
    accent: "bg-fx-accent/15 text-fx-accent border-fx-accent/25",
    purple: "bg-fx-purple/15 text-fx-purple border-fx-purple/25",
  };
  return (
    <span
      className={cn(
        "inline-flex items-center gap-1 px-2 py-0.5 text-[11.5px] font-medium rounded-full border whitespace-nowrap",
        tones[tone],
        className
      )}
    >
      {children}
    </span>
  );
}

export function PlatformAvatar({
  icon,
  color,
  size = "md",
}: {
  icon: string;
  color: string;
  size?: "sm" | "md";
}) {
  const isImage = icon.startsWith("data:image/");
  const boxCls = size === "sm" ? "w-6 h-6 text-[10px] rounded-[7px]" : "w-8 h-8 text-[11px] rounded-[9px]";
  if (isImage) {
    return (
      <img
        src={icon}
        alt="icon"
        className={cn(boxCls, "object-cover border border-fx-border shrink-0")}
      />
    );
  }
  return (
    <span
      className={cn(
        boxCls,
        "inline-flex items-center justify-center font-bold border border-fx-border bg-fx-bg2 shrink-0 tracking-tight px-1 overflow-hidden"
      )}
      style={{ color }}
    >
      {icon.slice(0, 4)}
    </span>
  );
}

export function Modal({
  open,
  onClose,
  title,
  maxWidth = "max-w-2xl",
  children,
}: {
  open: boolean;
  onClose: () => void;
  title: string;
  maxWidth?: string;
  children: React.ReactNode;
}) {
  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open, onClose]);

  if (!open) return null;

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/45"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div
        className={cn(
          "w-full bg-fx-card border border-fx-border2 rounded-[13px] shadow-xl flex flex-col max-h-[90vh] overflow-hidden fx-page-enter",
          maxWidth
        )}
      >
        <div className="flex items-center justify-between px-5 py-3.5 bg-fx-bg2 border-b border-fx-border">
          <h3 className="text-[15px] font-semibold text-fx-tx">{title}</h3>
          <Button variant="ghost" size="icon" onClick={onClose} aria-label="关闭弹窗">
            <X size={16} />
          </Button>
        </div>
        {children}
      </div>
    </div>
  );
}

export function DropdownMenu({
  trigger,
  children,
}: {
  trigger: (toggle: () => void, open: boolean) => React.ReactNode;
  children: (close: () => void) => React.ReactNode;
}) {
  const [open, setOpen] = React.useState(false);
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

  return (
    <div ref={ref} className="relative inline-block">
      {trigger(() => setOpen((o) => !o), open)}
      {open && (
        <div className="absolute right-0 mt-1.5 w-48 z-40 bg-fx-card border border-fx-border2 rounded-[10px] shadow-lg py-1.5 text-[13px] fx-page-enter">
          {children(() => setOpen(false))}
        </div>
      )}
    </div>
  );
}

export function DropdownItem({
  onClick,
  danger,
  disabled,
  children,
}: {
  onClick: () => void;
  danger?: boolean;
  disabled?: boolean;
  children: React.ReactNode;
}) {
  return (
    <button
      type="button"
      disabled={disabled}
      onClick={onClick}
      className={cn(
        "w-full px-3 py-1.5 text-left flex items-center gap-2 transition-colors cursor-pointer disabled:opacity-40 disabled:cursor-not-allowed",
        danger
          ? "text-fx-danger hover:bg-fx-danger/10"
          : "text-fx-tx hover:bg-fx-hover"
      )}
    >
      {children}
    </button>
  );
}
