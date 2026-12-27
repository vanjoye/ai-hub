import React, { useMemo, useRef, useState } from "react";
import {
  Check,
  Copy,
  Download,
  Edit3,
  Plus,
  Search,
  Sliders,
  Star,
  Trash2,
  Upload,
} from "lucide-react";
import { hubApi } from "../api";
import { useHubStore } from "../store/useHubStore";
import { PromptDto, PromptInput } from "../types";
import { Badge, Button, Modal } from "./ui";

function extractVariables(template: string): string[] {
  const regex = /\{\{\s*([^{}]+?)\s*\}\}/g;
  const found: string[] = [];
  let match: RegExpExecArray | null;
  while ((match = regex.exec(template)) !== null) {
    const key = match[1].trim();
    if (key && !found.includes(key)) {
      found.push(key);
    }
  }
  return found;
}

function renderTemplate(template: string, values: Record<string, string>): string {
  return template.replace(/\{\{\s*([^{}]+?)\s*\}\}/g, (_, rawKey: string) => {
    const k = rawKey.trim();
    return values[k]?.trim() ? values[k].trim() : `{{${k}}}`;
  });
}

export function PromptsView() {
  const { prompts, promptCategories, loadBootstrap, notify } = useHubStore();

  const [activeCatId, setActiveCatId] = useState("all");
  const [favOnly, setFavOnly] = useState(false);
  const [search, setSearch] = useState("");
  const [newCatName, setNewCatName] = useState("");

  // Edit / Create Prompt Modal
  const [editModalOpen, setEditModalOpen] = useState(false);
  const [form, setForm] = useState<PromptInput>({
    categoryId: "",
    title: "",
    content: "",
    tags: [],
    isFavorite: false,
  });
  const [tagText, setTagText] = useState("");

  // Variable Fill Modal ({{股票名称}}, {{研究主题}}, etc.)
  const [varPrompt, setVarPrompt] = useState<PromptDto | null>(null);
  const [varValues, setVarValues] = useState<Record<string, string>>({});

  const fileInputRef = useRef<HTMLInputElement>(null);

  const filtered = useMemo(() => {
    const q = search.trim().toLowerCase();
    return prompts.filter((p) => {
      if (activeCatId !== "all" && p.categoryId !== activeCatId) return false;
      if (favOnly && !p.isFavorite) return false;
      if (!q) return true;
      return (
        p.title.toLowerCase().includes(q) ||
        p.content.toLowerCase().includes(q) ||
        p.categoryName.toLowerCase().includes(q) ||
        p.tags.some((t) => t.toLowerCase().includes(q))
      );
    });
  }, [prompts, activeCatId, favOnly, search]);

  const openNewPrompt = () => {
    const defaultCat =
      activeCatId !== "all"
        ? activeCatId
        : promptCategories[0]?.id ?? "cat-daily";
    setForm({
      categoryId: defaultCat,
      title: "",
      content: "",
      tags: [],
      isFavorite: false,
    });
    setTagText("");
    setEditModalOpen(true);
  };

  const openEditPrompt = (p: PromptDto) => {
    setForm({
      id: p.id,
      categoryId: p.categoryId,
      title: p.title,
      content: p.content,
      tags: p.tags,
      isFavorite: p.isFavorite,
    });
    setTagText(p.tags.join(", "));
    setEditModalOpen(true);
  };

  const handleSavePrompt = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      const parsedTags = tagText
        .split(/[,，]/)
        .map((t) => t.trim())
        .filter(Boolean);
      await hubApi.savePrompt({ ...form, tags: parsedTags });
      setEditModalOpen(false);
      await loadBootstrap();
      notify("提示词已保存至本地库", "success");
    } catch (err) {
      notify(String(err), "error");
    }
  };

  const handleDelete = async (p: PromptDto) => {
    try {
      await hubApi.deletePrompt(p.id);
      await loadBootstrap();
      notify(`已删除提示词「${p.title}」`, "info");
    } catch (err) {
      notify(String(err), "error");
    }
  };

  const handleToggleFavorite = async (p: PromptDto) => {
    await hubApi.savePrompt({
      id: p.id,
      categoryId: p.categoryId,
      title: p.title,
      content: p.content,
      tags: p.tags,
      isFavorite: !p.isFavorite,
    });
    await loadBootstrap();
  };

  const handleUsePrompt = async (p: PromptDto) => {
    const vars = extractVariables(p.content);
    if (vars.length > 0) {
      const init: Record<string, string> = {};
      for (const v of vars) init[v] = "";
      setVarValues(init);
      setVarPrompt(p);
      return;
    }
    await navigator.clipboard.writeText(p.content);
    notify("已复制到剪贴板（本软件默认不自动向第三方网站发送内容）", "success");
  };

  const handleCopyRenderedPrompt = async () => {
    if (!varPrompt) return;
    const finalContent = renderTemplate(varPrompt.content, varValues);
    await navigator.clipboard.writeText(finalContent);
    setVarPrompt(null);
    notify("已生成完整提示词并复制到剪贴板", "success");
  };

  const handleCreateCategory = async () => {
    if (!newCatName.trim()) return;
    try {
      await hubApi.createPromptCategory(newCatName.trim());
      setNewCatName("");
      await loadBootstrap();
      notify("已新增自定义提示词分类", "success");
    } catch (err) {
      notify(String(err), "error");
    }
  };

  const handleExportPrompts = () => {
    const exportItems: PromptInput[] = prompts.map((p) => ({
      categoryId: p.categoryId,
      title: p.title,
      content: p.content,
      tags: p.tags,
      isFavorite: p.isFavorite,
    }));
    const blob = new Blob([JSON.stringify(exportItems, null, 2)], {
      type: "application/json",
    });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = "aihub-prompts-export.json";
    a.click();
    URL.revokeObjectURL(url);
    notify("已导出提示词 JSON 文件", "success");
  };

  const handleImportFile = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = async () => {
      try {
        await hubApi.importPromptsJson(String(reader.result ?? "[]"));
        await loadBootstrap();
        notify("提示词导入成功", "success");
      } catch (err) {
        notify(String(err), "error");
      }
    };
    reader.readAsText(file);
    e.target.value = "";
  };

  const activeVars = varPrompt ? extractVariables(varPrompt.content) : [];

  return (
    <div className="flex-1 flex flex-col h-screen overflow-hidden fx-page-enter">
      <header className="px-6 py-3 border-b border-fx-border bg-fx-bg flex items-center justify-between gap-3 flex-wrap shrink-0">
        <div className="flex items-center gap-3">
          <h1 className="text-[17px] font-bold text-fx-tx">本地提示词库</h1>
          <Badge tone="neutral">{filtered.length} 条</Badge>
        </div>

        <div className="flex items-center gap-2 flex-wrap">
          <div className="relative w-52">
            <Search
              size={14}
              className="absolute left-2.5 top-1/2 -translate-y-1/2 text-fx-tx3"
            />
            <input
              type="text"
              placeholder="搜索标题、正文或标签..."
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              className="w-full h-8 pl-8 pr-2.5 rounded-[8px] bg-fx-bg2 border border-fx-border2 text-xs focus:outline-none focus:border-fx-primary"
            />
          </div>

          <Button
            variant={favOnly ? "accent" : "secondary"}
            size="sm"
            onClick={() => setFavOnly((f) => !f)}
          >
            <Star size={12} />
            仅看收藏
          </Button>

          <input
            ref={fileInputRef}
            type="file"
            accept=".json"
            className="hidden"
            onChange={handleImportFile}
          />
          <Button
            variant="secondary"
            size="sm"
            onClick={() => fileInputRef.current?.click()}
          >
            <Upload size={12} />
            导入
          </Button>
          <Button variant="secondary" size="sm" onClick={handleExportPrompts}>
            <Download size={12} />
            导出
          </Button>

          <Button variant="primary" size="md" onClick={openNewPrompt}>
            <Plus size={15} />
            新增提示词
          </Button>
        </div>
      </header>

      {/* Category Filter Strip */}
      <div className="px-6 py-2.5 bg-fx-bg2 border-b border-fx-border flex items-center justify-between gap-2 flex-wrap">
        <div className="flex items-center gap-1.5 flex-wrap">
          <button
            type="button"
            onClick={() => setActiveCatId("all")}
            className={`px-2.5 py-1 rounded-[7px] text-xs cursor-pointer ${
              activeCatId === "all"
                ? "bg-fx-primary text-[#FFFCF0] font-medium"
                : "bg-fx-card text-fx-tx2 border border-fx-border hover:bg-fx-hover"
            }`}
          >
            全部分类
          </button>
          {promptCategories.map((cat) => (
            <button
              key={cat.id}
              type="button"
              onClick={() => setActiveCatId(cat.id)}
              className={`px-2.5 py-1 rounded-[7px] text-xs cursor-pointer ${
                activeCatId === cat.id
                  ? "bg-fx-primary text-[#FFFCF0] font-medium"
                  : "bg-fx-card text-fx-tx2 border border-fx-border hover:bg-fx-hover"
              }`}
            >
              {cat.name}
            </button>
          ))}
        </div>

        <div className="flex items-center gap-1.5">
          <input
            type="text"
            placeholder="新增自定义分类..."
            value={newCatName}
            onChange={(e) => setNewCatName(e.target.value)}
            className="h-7 px-2 rounded-[7px] bg-fx-card border border-fx-border2 text-xs w-32"
          />
          {newCatName.trim() && (
            <Button
              variant="secondary"
              size="sm"
              onClick={() => void handleCreateCategory()}
            >
              添加
            </Button>
          )}
        </div>
      </div>

      {/* Prompt Cards */}
      <div className="flex-1 overflow-y-auto p-6">
        <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
          {filtered.map((p) => {
            const vars = extractVariables(p.content);
            return (
              <div
                key={p.id}
                className="p-4 rounded-[12px] bg-fx-card border border-fx-border shadow-sm flex flex-col gap-3"
              >
                <div className="flex items-start justify-between gap-2">
                  <div className="min-w-0">
                    <div className="font-semibold text-[14.5px] text-fx-tx flex items-center gap-2">
                      <span className="truncate">{p.title}</span>
                    </div>
                    <div className="flex items-center gap-1.5 flex-wrap mt-1">
                      <Badge tone="accent">{p.categoryName}</Badge>
                      {vars.length > 0 && (
                        <Badge tone="primary">
                          含 {vars.length} 个变量模板
                        </Badge>
                      )}
                      {p.tags.map((t) => (
                        <Badge key={t} tone="neutral">
                          #{t}
                        </Badge>
                      ))}
                    </div>
                  </div>
                  <button
                    type="button"
                    onClick={() => void handleToggleFavorite(p)}
                    className="p-1 text-fx-tx2 hover:text-fx-warning cursor-pointer"
                    title="收藏提示词"
                  >
                    <Star
                      size={15}
                      className={
                        p.isFavorite ? "text-fx-warning fill-current" : ""
                      }
                    />
                  </button>
                </div>

                <pre className="p-3 rounded-[9px] bg-fx-bg2 border border-fx-border text-xs text-fx-tx2 whitespace-pre-wrap font-sans max-h-40 overflow-y-auto select-text">
                  {p.content}
                </pre>

                <div className="flex items-center justify-between pt-1 mt-auto">
                  <Button
                    variant="primary"
                    size="sm"
                    onClick={() => void handleUsePrompt(p)}
                  >
                    {vars.length > 0 ? <Sliders size={12} /> : <Copy size={12} />}
                    {vars.length > 0 ? "填写变量并复制" : "一键复制"}
                  </Button>
                  <div className="flex items-center gap-1">
                    <Button
                      variant="ghost"
                      size="icon"
                      onClick={() => openEditPrompt(p)}
                    >
                      <Edit3 size={14} />
                    </Button>
                    <Button
                      variant="ghost"
                      size="icon"
                      onClick={() => void handleDelete(p)}
                    >
                      <Trash2 size={14} className="text-fx-danger" />
                    </Button>
                  </div>
                </div>
              </div>
            );
          })}
        </div>
      </div>

      {/* Add / Edit Prompt Modal */}
      <Modal
        open={editModalOpen}
        onClose={() => setEditModalOpen(false)}
        title={form.id ? "编辑提示词" : "新增本地提示词"}
        maxWidth="max-w-xl"
      >
        <form onSubmit={(e) => void handleSavePrompt(e)}>
          <div className="p-5 space-y-3.5 text-xs">
            <div className="grid grid-cols-2 gap-3">
              <div>
                <label className="block font-semibold text-fx-tx2 mb-1">
                  标题 *
                </label>
                <input
                  required
                  type="text"
                  value={form.title}
                  onChange={(e) => setForm({ ...form, title: e.target.value })}
                  className="w-full h-8.5 px-2.5 rounded-[8px] bg-fx-bg2 border border-fx-border2"
                />
              </div>
              <div>
                <label className="block font-semibold text-fx-tx2 mb-1">
                  分类 *
                </label>
                <select
                  value={form.categoryId}
                  onChange={(e) =>
                    setForm({ ...form, categoryId: e.target.value })
                  }
                  className="w-full h-8.5 px-2.5 rounded-[8px] bg-fx-bg2 border border-fx-border2"
                >
                  {promptCategories.map((c) => (
                    <option key={c.id} value={c.id}>
                      {c.name}
                    </option>
                  ))}
                </select>
              </div>
            </div>

            <div>
              <label className="block font-semibold text-fx-tx2 mb-1">
                标签（用逗号分隔）
              </label>
              <input
                type="text"
                placeholder="例如：投研, 财报, 结构化"
                value={tagText}
                onChange={(e) => setTagText(e.target.value)}
                className="w-full h-8.5 px-2.5 rounded-[8px] bg-fx-bg2 border border-fx-border2"
              />
            </div>

            <div>
              <label className="block font-semibold text-fx-tx2 mb-1">
                提示词模板正文 *（支持 <span className="font-mono">{"{{股票名称}}"}</span>、
                <span className="font-mono">{"{{研究主题}}"}</span> 等任意双花括号变量）
              </label>
              <textarea
                required
                rows={8}
                value={form.content}
                onChange={(e) => setForm({ ...form, content: e.target.value })}
                className="w-full p-2.5 rounded-[8px] bg-fx-bg2 border border-fx-border2 leading-relaxed"
              />
            </div>

            <label className="inline-flex items-center gap-2 cursor-pointer">
              <input
                type="checkbox"
                checked={form.isFavorite}
                onChange={(e) =>
                  setForm({ ...form, isFavorite: e.target.checked })
                }
              />
              <span>加入收藏</span>
            </label>
          </div>
          <div className="px-5 py-3 bg-fx-bg2 border-t border-fx-border flex justify-end gap-2">
            <Button
              type="button"
              variant="secondary"
              onClick={() => setEditModalOpen(false)}
            >
              取消
            </Button>
            <Button type="submit" variant="primary">
              <Check size={14} />
              保存提示词
            </Button>
          </div>
        </form>
      </Modal>

      {/* Variable Template Fill Dialog (Section 11) */}
      <Modal
        open={Boolean(varPrompt)}
        onClose={() => setVarPrompt(null)}
        title={`填写模板变量 · ${varPrompt?.title ?? ""}`}
        maxWidth="max-w-xl"
      >
        <div className="p-5 space-y-4 text-xs">
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
            {activeVars.map((vKey) => (
              <div key={vKey}>
                <label className="block font-semibold text-fx-tx2 mb-1">
                  {vKey}
                </label>
                <input
                  type="text"
                  placeholder={`请输入${vKey}...`}
                  value={varValues[vKey] ?? ""}
                  onChange={(e) =>
                    setVarValues((prev) => ({ ...prev, [vKey]: e.target.value }))
                  }
                  className="w-full h-8.5 px-2.5 rounded-[8px] bg-fx-bg2 border border-fx-border2"
                />
              </div>
            ))}
          </div>

          <div>
            <div className="font-semibold text-fx-tx2 mb-1">实时生成预览</div>
            <pre className="p-3 rounded-[9px] bg-fx-bg2 border border-fx-border whitespace-pre-wrap font-sans max-h-48 overflow-y-auto select-text text-fx-tx">
              {varPrompt ? renderTemplate(varPrompt.content, varValues) : ""}
            </pre>
          </div>
        </div>
        <div className="px-5 py-3 bg-fx-bg2 border-t border-fx-border flex justify-end gap-2">
          <Button variant="secondary" onClick={() => setVarPrompt(null)}>
            取消
          </Button>
          <Button variant="primary" onClick={() => void handleCopyRenderedPrompt()}>
            <Copy size={13} />
            复制完整提示词到剪贴板
          </Button>
        </div>
      </Modal>
    </div>
  );
}
