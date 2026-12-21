import { ChevronsDown, Lock, Pin, Reply, Trash } from "lucide-preact";
import { useEffect, useRef, useState } from "preact/hooks";

import CommentForm from "@/client/components/CommentForm";
import CommentList from "@/client/components/CommentList";
import ReactionBar from "@/client/components/ReactionBar";
import { useCommentReplies } from "@/client/hooks/useCommentReplies";
import { useCommentStore } from "@/client/store";
import { getRuntimeConfig } from "@/config/runtime";
import type { Comment } from "@/shared/api/types";
import { Button } from "@/shared/components/Button";
import { IconButton } from "@/shared/components/IconButton";
import { MaskedCatIcon } from "@/shared/components/MaskedCatIcon";
import { toast } from "@/shared/components/ToastHost";
import {
  ANONYMOUS_AVATAR,
  commentAvatar,
  DEFAULT_AVATAR,
  formatDate,
} from "@/shared/helper";
import { useI18n } from "@/shared/i18n";

interface Props {
  comment: Comment;
  onDeleteComment?: (deletedComment: Comment) => void;
  onReplyCreated?: (createdComment: Comment) => void;
}

const toSafeHttpUrl = (raw: string) => {
  try {
    if (!raw) return null;
    const parsed = new URL(raw);
    if (parsed.protocol === "http:" || parsed.protocol === "https:") {
      return parsed.toString();
    }
    return null;
  } catch {
    return null;
  }
};

const findCommentById = (
  comments: Comment[],
  id: number,
): Comment | undefined => {
  for (const comment of comments) {
    if (comment.id === id) return comment;
    if (comment.replies?.length) {
      const matched = findCommentById(comment.replies, id);
      if (matched) return matched;
    }
  }
};

export default ({ comment, onDeleteComment, onReplyCreated }: Props) => {
  const isRootComment = comment.parent_id == null;
  const comments = useCommentStore((state) => state.comments);
  const deleteComment = useCommentStore((state) => state.deleteComment);
  const setCommentSticky = useCommentStore((state) => state.setCommentSticky);
  const updateCommentReaction = useCommentStore(
    (state) => state.updateCommentReaction,
  );
  const sort = useCommentStore((state) => state.sort);
  const highlightedCommentId = useCommentStore(
    (state) => state.highlightedCommentId,
  );
  const siteId = getRuntimeConfig().site_id;
  const [isReply, setIsReply] = useState(false);
  const [isDeleteConfirmOpen, setIsDeleteConfirmOpen] = useState(false);
  const [deletePopoverPos, setDeletePopoverPos] = useState<{
    left: number;
    top: number;
  } | null>(null);
  const deleteAnchorRef = useRef<HTMLSpanElement>(null);
  const deletePopoverRef = useRef<HTMLDivElement>(null);
  const safeWebsite = toSafeHttpUrl(comment.website);
  const {
    replies,
    hasMoreReplies,
    isLoadingReplies,
    handleReplyCreated,
    handleDeleteReply,
    handleLoadMoreReplies,
  } = useCommentReplies({
    comment,
    isRootComment,
    siteId,
    sort,
    onReplyCreated,
  });
  const { t } = useI18n();

  useEffect(() => {
    if (!isDeleteConfirmOpen) return;
    const close = () => setIsDeleteConfirmOpen(false);
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== "Escape") return;
      setIsDeleteConfirmOpen(false);
      deleteAnchorRef.current
        ?.querySelector<HTMLButtonElement>("button")
        ?.focus();
    };
    const onPointerDown = (event: PointerEvent) => {
      const target = event.target as Node | null;
      if (
        target &&
        (deleteAnchorRef.current?.contains(target) ||
          deletePopoverRef.current?.contains(target))
      ) {
        return;
      }
      close();
    };
    window.addEventListener("keydown", onKeyDown);
    document.addEventListener("pointerdown", onPointerDown);
    window.addEventListener("resize", close);
    window.addEventListener("scroll", close, true);
    return () => {
      window.removeEventListener("keydown", onKeyDown);
      document.removeEventListener("pointerdown", onPointerDown);
      window.removeEventListener("resize", close);
      window.removeEventListener("scroll", close, true);
    };
  }, [isDeleteConfirmOpen]);

  const replyNickname = (id: number | null) => {
    if (id == null) return undefined;
    return findCommentById(comments, id)?.nickname;
  };

  const handleClickReply = () => {
    setIsReply(!isReply);
  };

  const handleClickDelete = () => {
    if (isDeleteConfirmOpen) {
      setIsDeleteConfirmOpen(false);
      return;
    }
    const anchor = deleteAnchorRef.current;
    if (anchor) {
      const rect = anchor.getBoundingClientRect();
      const width = Math.min(224, window.innerWidth - 16);
      const estimatedHeight = 108;
      const left = Math.min(
        Math.max(8, rect.left),
        Math.max(8, window.innerWidth - width - 8),
      );
      const top =
        rect.bottom + 6 + estimatedHeight <= window.innerHeight - 8
          ? rect.bottom + 6
          : Math.max(8, rect.top - estimatedHeight - 6);
      setDeletePopoverPos({ left, top });
    }
    setIsDeleteConfirmOpen(true);
  };

  const handleConfirmDelete = async () => {
    setIsDeleteConfirmOpen(false);
    try {
      await deleteComment(comment.id);
      toast.success(t("client.commentDeleted"));
      onDeleteComment?.(comment);
    } catch (error) {
      toast.error(
        error instanceof Error ? error.message : t("client.deleteFailed"),
      );
    }
  };

  const handleClickPin = async () => {
    try {
      await setCommentSticky(comment.id, !comment.is_sticky);
      toast.success(
        comment.is_sticky
          ? t("client.commentUnpinned")
          : t("client.commentPinned"),
      );
    } catch (error) {
      toast.error(
        error instanceof Error ? error.message : t("client.pinFailed"),
      );
    }
  };

  const handleSelectReaction = (reaction: string) => {
    return updateCommentReaction(comment.id, reaction);
  };

  return (
    <div
      data-testid="comment-card"
      className={`group py-2 rounded-md transition-all hover:bg-(--yo-surface-soft) sm:py-3 ${comment.parent_id ? "ml-6 sm:ml-12" : ""} ${highlightedCommentId === comment.id ? "yo-highlight" : ""}`}
    >
      <div className="flex items-start gap-2 sm:gap-2.5">
        <div className={`w-8 h-8 sm:w-11 sm:h-11 rounded-full`}>
          <img
            className="w-full h-full rounded-full bg-(--yo-surface-strong) object-cover"
            src={commentAvatar(comment)}
            alt={
              comment.is_anonymous
                ? t("client.anonymousAvatar")
                : t("common.avatar")
            }
            onError={(event) => {
              const fallback = comment.is_anonymous
                ? ANONYMOUS_AVATAR
                : DEFAULT_AVATAR;
              if (event.currentTarget.src !== fallback) {
                event.currentTarget.src = fallback;
              }
            }}
          />
        </div>
        <div className="flex-1 min-w-0">
          <div className="flex items-center gap-x-1.5 text-[12px] sm:gap-x-2">
            <span className="text-[14px] font-bold tracking-tight">
              {safeWebsite ? (
                <a
                  href={safeWebsite}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="hover:underline"
                >
                  {comment.nickname}
                </a>
              ) : (
                <span>{comment.nickname}</span>
              )}
              {comment.parent_id && (
                <span>&gt;{replyNickname(comment.parent_id)}</span>
              )}
            </span>
            <span>{formatDate(comment.created_at)}</span>
            {comment.is_anonymous ? (
              <span
                title={t("client.anonymousComment")}
                className="inline-flex text-(--yo-text-muted)"
              >
                <MaskedCatIcon size={12} strokeWidth={2} />
              </span>
            ) : null}
            {comment.is_private ? (
              <span
                title={t("client.privateComment")}
                className="inline-flex text-(--yo-text-muted)"
              >
                <Lock size={12} strokeWidth={2} />
              </span>
            ) : null}
            {comment.is_sticky ? (
              <span
                title={t("client.stickyComment")}
                className="inline-flex text-(--yo-text-muted)"
              >
                <Pin size={12} strokeWidth={2} fill="currentColor" />
              </span>
            ) : null}
          </div>
          <div
            className="w-full mt-1.5 comment-content sm:mt-2"
            dangerouslySetInnerHTML={{ __html: comment.content }}
          ></div>
          <div className="mt-1.5 flex flex-wrap items-center gap-1.5 text-xs sm:mt-2 sm:gap-2">
            <ReactionBar
              summary={comment.reactions}
              onSelect={handleSelectReaction}
              hideEmpty
              showPickerOnHover
            />
            <div className="flex items-center gap-1">
              <IconButton
                className="yo-compact"
                icon={Reply}
                label={isReply ? t("client.cancelReply") : t("client.reply")}
                pressed={isReply}
                onClick={handleClickReply}
              />
              {comment.can_pin ? (
                <IconButton
                  className="yo-compact"
                  icon={Pin}
                  label={
                    comment.is_sticky ? t("client.unpin") : t("client.pin")
                  }
                  pressed={comment.is_sticky}
                  onClick={() => void handleClickPin()}
                />
              ) : null}
            </div>
            {comment.can_delete ? (
              <span
                className="relative ml-1.5 inline-flex sm:ml-2"
                ref={deleteAnchorRef}
              >
                <IconButton
                  aria-expanded={isDeleteConfirmOpen}
                  className="yo-compact"
                  icon={Trash}
                  label={t("client.deleteComment")}
                  tone="danger"
                  onClick={handleClickDelete}
                />
              </span>
            ) : null}
            {isDeleteConfirmOpen && deletePopoverPos ? (
              <div
                aria-label={t("client.deleteConfirmTitle")}
                className="fixed z-50 w-56 rounded-lg border border-(--yo-surface-strong) bg-(--yo-surface) p-3 text-(--yo-text) shadow-lg"
                ref={deletePopoverRef}
                role="group"
                style={{
                  left: `${deletePopoverPos.left}px`,
                  top: `${deletePopoverPos.top}px`,
                }}
              >
                <p className="text-sm font-medium">
                  {t("client.deleteConfirmTitle")}
                </p>
                <div className="mt-3 flex justify-end gap-2">
                  <Button
                    autoFocus
                    size="sm"
                    type="button"
                    variant="secondary"
                    onClick={() => {
                      setIsDeleteConfirmOpen(false);
                      deleteAnchorRef.current
                        ?.querySelector<HTMLButtonElement>("button")
                        ?.focus();
                    }}
                  >
                    {t("common.cancel")}
                  </Button>
                  <Button
                    size="sm"
                    type="button"
                    variant="danger"
                    onClick={() => void handleConfirmDelete()}
                  >
                    {t("common.delete")}
                  </Button>
                </div>
              </div>
            ) : null}
          </div>
        </div>
      </div>
      {isReply ? (
        <div class="mt-1.5 sm:mt-2">
          <CommentForm
            parent_id={comment.id}
            cb={(createdReply) => {
              setIsReply(false);
              handleReplyCreated(createdReply);
            }}
          ></CommentForm>
        </div>
      ) : null}
      {isRootComment ? (
        <div>
          {replies.length > 0 && (
            <CommentList
              comments={replies}
              onDeleteComment={handleDeleteReply}
              onReplyCreated={handleReplyCreated}
            ></CommentList>
          )}
          {hasMoreReplies ? (
            <div className="mt-1.5 ml-8 sm:mt-2 sm:ml-14">
              <IconButton
                icon={ChevronsDown}
                label={
                  isLoadingReplies
                    ? t("client.loadingReplies")
                    : t("client.loadMoreReplies")
                }
                disabled={isLoadingReplies}
                onClick={handleLoadMoreReplies}
                className={isLoadingReplies ? "animate-pulse" : ""}
              />
            </div>
          ) : null}
        </div>
      ) : null}
    </div>
  );
};
