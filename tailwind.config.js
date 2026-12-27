/** @type {import('tailwindcss').Config} */
export default {
  darkMode: ["class", '[data-theme="dark"]'],
  content: ["./index.html", "./src/**/*.{ts,tsx}"],
  theme: {
    extend: {
      colors: {
        fx: {
          bg: "var(--fx-bg)",
          bg2: "var(--fx-bg-2)",
          card: "var(--fx-card)",
          hover: "var(--fx-hover)",
          border: "var(--fx-border)",
          border2: "var(--fx-border-2)",
          tx: "var(--fx-tx)",
          tx2: "var(--fx-tx-2)",
          tx3: "var(--fx-tx-3)",
          primary: "var(--fx-primary)",
          accent: "var(--fx-accent)",
          success: "var(--fx-success)",
          warning: "var(--fx-warning)",
          danger: "var(--fx-danger)",
          purple: "var(--fx-purple)",
        },
      },
      borderRadius: {
        fx: "10px",
        fxlg: "13px",
      },
      fontFamily: {
        sans: [
          '"Segoe UI"',
          '"Microsoft YaHei UI"',
          '"Microsoft YaHei"',
          '"PingFang SC"',
          "system-ui",
          "sans-serif",
        ],
        mono: ['"Cascadia Mono"', "Consolas", "ui-monospace", "monospace"],
      },
      transitionDuration: {
        fx: "180ms",
      },
    },
  },
  plugins: [],
};
