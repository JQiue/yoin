import { create } from "zustand";

import type { CommentsState } from "@/client/types";
import { getRuntimeConfig } from "@/config/runtime";
import {
  deleteComment,
  fetchCommentsList,
  fetchPublicSiteConfig,
  fetchReactions,
  setCommentSticky,
  upsertReaction,
} from "@/shared/api";
import type { Comment, ReactionSummary } from "@/shared/api/types";

const emptyReactions = (): ReactionSummary => ({
  counts: {},
  my_reaction: null,
});

const mapCommentById = (
  comments: Comment[],
  id: number,
  updater: (comment: Comment) => Comment,
): Comment[] => {
  return comments.map((comment) => {
    if (comment.id === id) {
      return updater(comment);
    }
    if (comment.replies?.length) {
      return {
        ...comment,
        replies: mapCommentById(comment.replies, id, updater),
      };
    }
    return comment;
  });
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
  return undefined;
};

const applyOptimisticReaction = (
  summary: ReactionSummary,
  reaction: string,
): ReactionSummary => {
  const counts = { ...summary.counts };
  if (summary.my_reaction === reaction) {
    const next = (counts[reaction] ?? 0) - 1;
    if (next > 0) counts[reaction] = next;
    else delete counts[reaction];
    return { counts, my_reaction: null };
  }
  if (summary.my_reaction) {
    const previous = (counts[summary.my_reaction] ?? 0) - 1;
    if (previous > 0) counts[summary.my_reaction] = previous;
    else delete counts[summary.my_reaction];
  }
  counts[reaction] = (counts[reaction] ?? 0) + 1;
  return { counts, my_reaction: reaction };
};

const removeCommentById = (comments: Comment[], id: number): Comment[] => {
  return comments
    .filter((comment) => comment.id !== id)
    .map((comment) => ({
      ...comment,
      replies: comment.replies
        ? removeCommentById(comment.replies, id)
        : comment.replies,
    }));
};

export const useCommentStore = create<CommentsState>((set, get) => ({
  comments: [],
  total: 0,
  pageOffset: 1,
  pageSize: 10,
  totalPages: 0,
  sort: "created_desc",
  isLoading: false,
  highlightedCommentId: null,
  pageReactions: emptyReactions(),
  siteConfig: null,
  setComments: (comments) => set({ comments }),
  highlightComment: (id) => {
    set({ highlightedCommentId: id });
    window.setTimeout(() => {
      if (get().highlightedCommentId === id) {
        set({ highlightedCommentId: null });
      }
    }, 2600);
  },
  fetchSiteConfig: async () => {
    const config = getRuntimeConfig();
    if (config.site_id == null) return;
    const { data } = await fetchPublicSiteConfig(config.site_id);
    set({ siteConfig: data });
  },
  fetchComments: async (pageOffset = 1, append = false) => {
    const config = getRuntimeConfig();
    const { comments: oldComments, pageSize, sort } = get();
    if (config.site_id == null) {
      return;
    }
    set({ isLoading: true });
    try {
      const {
        data: { items, total, total_pages },
      } = await fetchCommentsList(
        config.site_id,
        pageOffset,
        pageSize,
        location.pathname,
        sort,
      );
      set({
        comments: append ? [...oldComments, ...items] : items,
        total,
        pageOffset,
        totalPages: total_pages,
      });
    } catch (error) {
      console.error("Failed to fetch comments", error);
    } finally {
      set({ isLoading: false });
    }
  },
  fetchNextPage: async () => {
    const { pageOffset, fetchComments } = get();
    fetchComments(pageOffset + 1, true);
  },
  changeSort: (newSort: string) => {
    set({ sort: newSort, pageOffset: 1 });
    get().fetchComments();
  },
  deleteComment: async (id: number) => {
    const { comments, total } = get();
    set({
      comments: removeCommentById(comments, id),
      total: Math.max(0, total - 1),
    });
    try {
      await deleteComment(id);
    } catch (error) {
      set({ comments, total });
      throw error;
    }
  },
  setCommentSticky: async (id: number, isSticky: boolean) => {
    const { data } = await setCommentSticky(id, isSticky);
    set({
      comments: mapCommentById(get().comments, id, (comment) => ({
        ...comment,
        is_sticky: data.is_sticky,
        can_pin: data.can_pin,
      })),
    });
    await get().fetchComments();
  },
  updateCommentReaction: async (id: number, reaction: string) => {
    const config = getRuntimeConfig();
    if (config.site_id == null) return;
    const previous = findCommentById(get().comments, id)?.reactions;
    if (previous) {
      const optimistic = applyOptimisticReaction(previous, reaction);
      set({
        comments: mapCommentById(get().comments, id, (comment) => ({
          ...comment,
          reactions: optimistic,
        })),
      });
    }
    try {
      const { data } = await upsertReaction(
        config.site_id,
        "comment",
        location.pathname,
        reaction,
        id,
      );
      set({
        comments: mapCommentById(get().comments, id, (comment) => ({
          ...comment,
          reactions: data,
        })),
      });
    } catch (error) {
      if (previous) {
        set({
          comments: mapCommentById(get().comments, id, (comment) => ({
            ...comment,
            reactions: previous,
          })),
        });
      }
      throw error;
    }
  },
  fetchPageReactions: async () => {
    const config = getRuntimeConfig();
    if (config.site_id == null) return;
    const { data } = await fetchReactions(
      config.site_id,
      "page",
      location.pathname,
    );
    set({ pageReactions: data });
  },
  updatePageReaction: async (reaction: string) => {
    const config = getRuntimeConfig();
    if (config.site_id == null) return;
    const previous = get().pageReactions;
    set({ pageReactions: applyOptimisticReaction(previous, reaction) });
    try {
      const { data } = await upsertReaction(
        config.site_id,
        "page",
        location.pathname,
        reaction,
      );
      set({ pageReactions: data });
    } catch (error) {
      set({ pageReactions: previous });
      throw error;
    }
  },
}));
