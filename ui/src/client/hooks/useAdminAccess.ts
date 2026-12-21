import { useEffect, useState } from "preact/hooks";

import { getRuntimeConfig } from "@/config/runtime";
import { fetchAdminCapabilities } from "@/shared/api";
import type { AdminCapabilities } from "@/shared/api/types";
import { storage } from "@/shared/helper";

let cachedToken: string | null = null;
let cachedIsAdmin = false;
let inflight: { token: string; promise: Promise<boolean> } | null = null;

const hasAnyPermission = (capabilities: AdminCapabilities) =>
  capabilities.global_permissions.length > 0 ||
  Object.values(capabilities.site_permissions).some(
    (permissions) => permissions.length > 0,
  );

const checkAdminAccess = (token: string): Promise<boolean> => {
  if (cachedToken === token) {
    return Promise.resolve(cachedIsAdmin);
  }
  if (inflight?.token === token) {
    return inflight.promise;
  }

  const promise = fetchAdminCapabilities()
    .then(({ data }) => hasAnyPermission(data))
    .catch(() => false)
    .then((isAdmin) => {
      cachedToken = token;
      cachedIsAdmin = isAdmin;
      if (inflight?.token === token) {
        inflight = null;
      }
      return isAdmin;
    });

  inflight = { token, promise };
  return promise;
};

export const getAdminUrl = () => {
  const config = getRuntimeConfig();
  const configured = config.admin_url?.trim();
  if (configured) {
    return new URL(configured, window.location.origin).toString();
  }
  const apiBase = config.api_base?.trim().replace(/\/+$/, "") ?? "";
  return new URL(`${apiBase}/admin`, window.location.origin).toString();
};

export const useAdminAccess = (enabled: boolean) => {
  const [isAdmin, setIsAdmin] = useState(false);

  useEffect(() => {
    if (!enabled) {
      setIsAdmin(false);
      return;
    }
    const token = storage.get("yoin:token");
    if (!token) {
      setIsAdmin(false);
      return;
    }

    let cancelled = false;
    void checkAdminAccess(token).then((result) => {
      if (!cancelled) {
        setIsAdmin(result);
      }
    });
    return () => {
      cancelled = true;
    };
  }, [enabled]);

  return isAdmin;
};
