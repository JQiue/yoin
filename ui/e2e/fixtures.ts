import type { Page } from "@playwright/test";

export const ADMIN_EMAIL = "e2e-admin@example.com";
export const ADMIN_PASSWORD = "secret12345";
export const DEFAULT_SITE_ID = 1;
export const ALLOWED_REACTIONS = ["👍", "❤️", "😄", "🎉", "👎"];
export const E2E_BASE_URL = `http://127.0.0.1:${process.env.E2E_PORT ?? 7420}`;

export interface ClientShellOptions {
  lang?: string;
  dark?: boolean;
  omitSiteId?: boolean;
}

export function uniqueSuffix(prefix: string): string {
  return `${prefix}-${Date.now()}-${Math.floor(Math.random() * 10_000)}`;
}

function shell(
  scriptSrc: string,
  mountScript: string,
  options: ClientShellOptions = {},
): string {
  const lang = options.lang ?? "en";
  const htmlAttrs = options.dark ? ' class="dark" data-theme="dark"' : "";
  return `<!doctype html>
<html lang="${lang}"${htmlAttrs}>
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>Yoin E2E</title>
  </head>
  <body>
    <div id="root"></div>
    <script src="${scriptSrc}"></script>
    <script>
      ${mountScript}
    </script>
  </body>
</html>`;
}

async function installShellRoute(
  page: Page,
  siteId = DEFAULT_SITE_ID,
  options: ClientShellOptions = {},
) {
  await page.route("**/__e2e/**", async (route) => {
    const pathname = new URL(route.request().url()).pathname;
    if (pathname.startsWith("/__e2e/admin")) {
      await route.fulfill({
        status: 200,
        contentType: "text/html; charset=utf-8",
        body: shell(
          "/static/admin.js",
          'new YoinAdmin({ containerId: "root" });',
        ),
      });
      return;
    }
    if (pathname.startsWith("/__e2e/client")) {
      const mountScript = options.omitSiteId
        ? 'new YoinClient({ containerId: "root" });'
        : `new YoinClient({ containerId: "root", site_id: ${siteId} });`;
      await route.fulfill({
        status: 200,
        contentType: "text/html; charset=utf-8",
        body: shell("/static/client.js", mountScript, options),
      });
      return;
    }
    await route.continue();
  });
}

export async function openAdminPage(page: Page) {
  await installShellRoute(page);
  await page.goto(`${E2E_BASE_URL}/__e2e/admin`);
}

export async function openClientPage(
  page: Page,
  pagePath: string,
  siteId = DEFAULT_SITE_ID,
  options: ClientShellOptions = {},
) {
  await installShellRoute(page, siteId, options);
  await page.goto(new URL(pagePath, E2E_BASE_URL).toString());
}

export function collectPageErrors(page: Page): string[] {
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(error.message));
  return errors;
}
