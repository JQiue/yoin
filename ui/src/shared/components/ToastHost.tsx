import { X } from "lucide-preact";
import { useEffect, useState } from "preact/hooks";

import { useI18n } from "@/shared/i18n";

type ToastTone = "success" | "error" | "info";

interface ToastItem {
  id: number;
  message: string;
  tone: ToastTone;
}

let nextId = 0;
let items: ToastItem[] = [];
const listeners = new Set<(next: ToastItem[]) => void>();

const emit = () => {
  for (const listener of listeners) listener(items);
};

export const dismissToast = (id: number) => {
  items = items.filter((item) => item.id !== id);
  emit();
};

export const toast = {
  show(message: string, tone: ToastTone = "info") {
    const id = ++nextId;
    items = [...items, { id, message, tone }];
    emit();
    window.setTimeout(() => dismissToast(id), 3600);
  },
  success(message: string) {
    toast.show(message, "success");
  },
  error(message: string) {
    toast.show(message, "error");
  },
  info(message: string) {
    toast.show(message, "info");
  },
};

const toneClass: Record<ToastTone, string> = {
  success: "border-(--yo-success) bg-(--yo-success-bg) text-(--yo-success)",
  error: "border-(--yo-danger) bg-(--yo-danger-bg) text-(--yo-danger)",
  info: "border-(--yo-surface-strong) bg-(--yo-surface) text-(--yo-text)",
};

export const ToastHost = () => {
  const { t } = useI18n();
  const [list, setList] = useState<ToastItem[]>(items);

  useEffect(() => {
    const listener = (next: ToastItem[]) => setList([...next]);
    listeners.add(listener);
    listener(items);
    return () => {
      listeners.delete(listener);
    };
  }, []);

  if (list.length === 0) return null;

  return (
    <div
      aria-live="polite"
      className="pointer-events-none fixed bottom-4 right-4 z-[60] flex w-[min(22rem,calc(100vw-2rem))] flex-col gap-2"
    >
      {list.map((item) => (
        <div
          className={`pointer-events-auto flex items-start justify-between gap-3 rounded-lg border px-3 py-2 text-sm shadow-sm ${toneClass[item.tone]}`}
          key={item.id}
          role={item.tone === "error" ? "alert" : "status"}
        >
          <span className="pt-0.5 leading-5">{item.message}</span>
          <button
            aria-label={t("common.close")}
            className="shrink-0 rounded p-0.5 opacity-70 transition-opacity hover:opacity-100"
            type="button"
            onClick={() => dismissToast(item.id)}
          >
            <X size={14} />
          </button>
        </div>
      ))}
    </div>
  );
};
