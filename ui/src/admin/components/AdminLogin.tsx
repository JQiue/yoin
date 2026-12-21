import Login from "@/client/components/Login";
import { useI18n } from "@/shared/i18n";

interface Props {
  error?: string;
  onSuccess: () => void;
}

export const AdminLogin = ({ error, onSuccess }: Props) => {
  const { t } = useI18n();
  return (
    <div className="flex min-h-screen items-center justify-center bg-(--yo-bg) px-3 text-(--yo-text) sm:px-4">
      <div className="w-full max-w-md">
        <div className="mb-4 flex items-center justify-center gap-2">
          <span className="flex h-9 w-9 items-center justify-center rounded-lg bg-(--yo-primary) text-base font-bold text-(--yo-primary-contrast)">
            Y
          </span>
          <div>
            <p className="text-base font-semibold leading-tight">Yoin</p>
            <p className="text-xs text-(--yo-text-muted)">
              {t("admin.brandSubtitle")}
            </p>
          </div>
        </div>
        <div className="rounded-xl border border-(--yo-surface-strong) bg-(--yo-surface) p-3 sm:p-4 shadow-sm sm:p-6">
          {error ? (
            <p className="mt-3 text-center text-sm text-(--yo-danger)">
              {error}
            </p>
          ) : null}
          <div className="mt-4">
            <Login onSuccess={onSuccess} />
          </div>
        </div>
      </div>
    </div>
  );
};
