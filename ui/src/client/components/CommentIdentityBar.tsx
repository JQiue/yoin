import { LogIn, LogOut, Settings } from "lucide-preact";
import type { TargetedEvent } from "preact";

import { getAdminUrl, useAdminAccess } from "@/client/hooks/useAdminAccess";
import type { StoredUser } from "@/client/hooks/useStoredUser";
import type { CommentForm } from "@/client/types";
import { IconButton } from "@/shared/components/IconButton";
import {
  ANONYMOUS_AVATAR,
  DEFAULT_AVATAR,
  guestLabel,
  userAvatar,
} from "@/shared/helper";
import { useI18n } from "@/shared/i18n";

interface Props {
  currentUser: StoredUser | null;
  fields: {
    name: keyof Omit<CommentForm, "content" | "is_private" | "is_anonymous">;
    placeholder: string;
    type: "text" | "email" | "url";
    inputMode?: "email" | "url";
    required?: boolean;
  }[];
  fieldValues: {
    nickname: string;
    email: string;
    website: string;
  };
  onInputChange: (
    e: TargetedEvent<HTMLTextAreaElement | HTMLInputElement>,
  ) => void;
  onInputBlur: (
    e: TargetedEvent<HTMLTextAreaElement | HTMLInputElement>,
  ) => void;
  onLoginClick: () => void;
  onLogout: () => void;
}

export default ({
  currentUser,
  fields,
  fieldValues,
  onInputChange,
  onInputBlur,
  onLoginClick,
  onLogout,
}: Props) => {
  const { t } = useI18n();
  const isAdmin = useAdminAccess(Boolean(currentUser));
  return (
    <div className="rounded-md bg-(--yo-surface-soft) px-2.5 py-2.5 sm:px-3 sm:py-3">
      <div className="flex items-center justify-between gap-3">
        {currentUser ? (
          <div className="flex min-w-0 items-center gap-3">
            <img
              className="h-10 w-10 rounded-full object-cover"
              src={userAvatar(currentUser.avatar)}
              alt={currentUser.nickname}
              onError={(event) => {
                if (event.currentTarget.src !== DEFAULT_AVATAR) {
                  event.currentTarget.src = DEFAULT_AVATAR;
                }
              }}
            />
            <div className="min-w-0">
              <div className="truncate text-sm font-semibold text-(--yo-text)">
                {currentUser.nickname}
              </div>
              <div className="truncate text-xs text-(--yo-text-muted)">
                {currentUser.email}
              </div>
            </div>
          </div>
        ) : (
          <div className="flex min-w-0 items-center gap-3">
            <span className="flex h-10 w-10 items-center justify-center overflow-hidden rounded-full bg-(--yo-surface-strong) text-(--yo-text-muted)">
              <img
                src={ANONYMOUS_AVATAR}
                alt={t("client.guestAvatar")}
                className="h-full w-full object-cover"
                onError={(event) => {
                  if (event.currentTarget.src !== DEFAULT_AVATAR) {
                    event.currentTarget.src = DEFAULT_AVATAR;
                  }
                }}
              />
            </span>
            <div className="min-w-0">
              <div className="text-sm font-semibold text-(--yo-text)">
                {guestLabel()}
              </div>
              <div className="text-xs text-(--yo-text-muted)">
                {t("client.guestHint")}
              </div>
            </div>
          </div>
        )}
        {currentUser ? (
          <div className="flex shrink-0 items-center gap-1">
            {isAdmin ? (
              <a
                aria-label={t("client.openAdmin")}
                className="inline-flex h-8 w-8 shrink-0 items-center justify-center rounded-md text-(--yo-text-muted) transition-colors hover:text-(--yo-text)"
                href={getAdminUrl()}
                rel="noopener noreferrer"
                target="_blank"
                title={t("client.openAdmin")}
              >
                <Settings size={16} strokeWidth={2} />
              </a>
            ) : null}
            <IconButton
              icon={LogOut}
              label={t("client.logout")}
              onClick={onLogout}
            />
          </div>
        ) : (
          <IconButton
            icon={LogIn}
            label={t("client.login")}
            onClick={onLoginClick}
          />
        )}
      </div>
      {currentUser ? null : (
        <div className="mt-3 grid grid-cols-1 gap-3 md:grid-cols-3">
          {fields.map((field) => (
            <input
              className="w-full rounded-md bg-(--yo-surface) px-3 py-2 outline-none placeholder:text-(--yo-text-soft) focus:bg-(--yo-surface) text-(--yo-text)"
              key={field.name}
              type={field.type as "text"}
              inputMode={field.inputMode}
              name={field.name}
              placeholder={field.placeholder}
              onBlur={onInputBlur}
              onChange={onInputChange}
              required={field.required !== false}
              value={fieldValues[field.name]}
            />
          ))}
        </div>
      )}
    </div>
  );
};
