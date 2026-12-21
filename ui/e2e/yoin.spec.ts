import {
  type APIRequestContext,
  expect,
  type Locator,
  type Page,
  type Route,
  test,
} from "@playwright/test";

import {
  ADMIN_EMAIL,
  ADMIN_PASSWORD,
  ALLOWED_REACTIONS,
  collectPageErrors,
  DEFAULT_SITE_ID,
  E2E_BASE_URL,
  openAdminPage,
  openClientPage,
  uniqueSuffix,
} from "./fixtures";

const DEFAULT_SITE_CONFIG = {
  allow_anonymous: true,
  allow_private: true,
  max_comment_length: 2048,
  comment_limit_seconds: 0,
  allowed_reactions: ALLOWED_REACTIONS,
};

async function seedAdmin(request: APIRequestContext): Promise<string> {
  const register = await request.post("/api/auth/register", {
    data: {
      email: ADMIN_EMAIL,
      password: ADMIN_PASSWORD,
      nickname: "E2E Admin",
      website: "",
    },
  });
  if (register.ok()) {
    const body = await register.json();
    if (body.code === "ok") {
      return body.data.token as string;
    }
  }

  return adminToken(request);
}

async function adminToken(request: APIRequestContext): Promise<string> {
  const login = await request.post("/api/auth/login", {
    data: {
      email: ADMIN_EMAIL,
      password: ADMIN_PASSWORD,
    },
  });
  expect(login.ok()).toBeTruthy();
  const loginBody = await login.json();
  expect(loginBody.code).toBe("ok");
  return loginBody.data.token as string;
}

interface ApiSite {
  id: number;
  name: string;
  url: string;
}

async function createSiteThroughApi(
  request: APIRequestContext,
  config: typeof DEFAULT_SITE_CONFIG,
): Promise<ApiSite> {
  const token = await adminToken(request);
  const name = uniqueSuffix("API Site");
  const slug = name.toLowerCase().replace(/[^a-z0-9]+/g, "-");
  const response = await request.post("/api/sites", {
    headers: { Authorization: `Bearer ${token}` },
    data: {
      name,
      url: `https://${slug}.example.com`,
      config,
    },
  });
  expect(response.ok()).toBeTruthy();
  const body = await response.json();
  expect(body.code).toBe("ok");
  return body.data as ApiSite;
}

interface ApiComment {
  id: number;
}

async function createCommentThroughApi(
  request: APIRequestContext,
  data: {
    content: string;
    pagePath: string;
    siteId?: number;
    parentId?: number | null;
    nickname?: string;
  },
): Promise<ApiComment> {
  const response = await request.post("/api/comments", {
    data: {
      site_id: data.siteId ?? DEFAULT_SITE_ID,
      nickname: data.nickname ?? "API Guest",
      website: "",
      content: data.content,
      page_path: data.pagePath,
      email: "api-guest@example.com",
      parent_id: data.parentId ?? null,
    },
  });
  expect(response.ok()).toBeTruthy();
  const body = await response.json();
  expect(body.code).toBe("ok");
  return body.data as ApiComment;
}

async function loginAdminThroughUi(page: Page) {
  await openAdminPage(page);
  await expect(
    page.getByRole("heading", { name: "Welcome back" }),
  ).toBeVisible();
  await page.getByPlaceholder("Email").fill(ADMIN_EMAIL);
  await page.getByPlaceholder("Password").fill(ADMIN_PASSWORD);
  await page.getByRole("button", { name: "Sign in", exact: true }).click();
  await expect(page.getByText("Signed in as")).toBeVisible();
  await expect(page.getByRole("heading", { name: "Sites" })).toBeVisible();
}

function siteCard(page: Page, name: string): Locator {
  return page
    .getByTestId("site-card")
    .filter({ has: page.getByRole("heading", { name }) });
}

function adminCommentCard(page: Page, content: string): Locator {
  return page.getByTestId("admin-comment-card").filter({ hasText: content });
}

function commentCards(page: Page, content: string): Locator {
  return page.getByTestId("comment-card").filter({
    has: page.locator(".comment-content", { hasText: content }),
  });
}

function commentCard(page: Page, content: string): Locator {
  return commentCards(page, content).first();
}

async function fillGuestIdentity(page: Page, prefix: string) {
  const nickname = `${prefix} Guest`;
  const emailPrefix = prefix.toLowerCase().replace(/[^a-z0-9]+/g, "-");
  const email = `${uniqueSuffix(emailPrefix)}@example.com`;
  await page.getByPlaceholder("nickname").fill(nickname);
  await page.getByPlaceholder("email").fill(email);
  await page.getByPlaceholder(/website/i).fill("https://guest.example.com");
  return { nickname, email };
}

async function submitMainComment(page: Page, content: string) {
  await page.locator('textarea[name="content"]').first().fill(content);
  await page.getByRole("button", { name: "Send", exact: true }).first().click();
}

async function sendComment(page: Page, content: string) {
  await submitMainComment(page, content);
  await expect(
    page.locator(".comment-content", { hasText: content }),
  ).toBeVisible();
}

test.beforeAll(async ({ request }) => {
  const token = await seedAdmin(request);
  const update = await request.patch("/api/sites", {
    headers: {
      Authorization: `Bearer ${token}`,
    },
    data: {
      id: DEFAULT_SITE_ID,
      config: DEFAULT_SITE_CONFIG,
    },
  });
  expect(update.ok()).toBeTruthy();
});

const fulfillAdminError =
  (message: string) =>
  async (route: Route): Promise<void> => {
    await route.fulfill({
      status: 500,
      contentType: "application/json",
      body: JSON.stringify({
        code: "internal_error",
        msg: message,
        data: null,
      }),
    });
  };

test("admin falls back to sign in when the stored token is invalid", async ({
  page,
}) => {
  const pageErrors = collectPageErrors(page);
  await page.addInitScript(() => {
    window.localStorage.setItem("yoin:token", JSON.stringify("invalid-token"));
  });
  await openAdminPage(page);
  await expect(
    page.getByRole("heading", { name: "Welcome back" }),
  ).toBeVisible();
  await expect(page.getByText("Network error: 401")).toBeVisible();

  await page.getByPlaceholder("Email").fill(ADMIN_EMAIL);
  await page.getByPlaceholder("Password").fill(ADMIN_PASSWORD);
  await page.getByRole("button", { name: "Sign in", exact: true }).click();
  await expect(page.getByText("Signed in as")).toBeVisible();
  expect(pageErrors).toEqual([]);
});

test("admin auth shows invalid credentials and supports logout", async ({
  page,
}) => {
  const pageErrors = collectPageErrors(page);
  await openAdminPage(page);
  await page.getByPlaceholder("Email").fill(ADMIN_EMAIL);
  await page.getByPlaceholder("Password").fill("wrong-password");
  await page.getByRole("button", { name: "Sign in", exact: true }).click();
  await expect(page.getByText("Invalid email or password")).toBeVisible();

  await page.getByPlaceholder("Password").fill(ADMIN_PASSWORD);
  await page.getByRole("button", { name: "Sign in", exact: true }).click();
  await expect(page.getByText("Signed in as")).toBeVisible();

  await page.getByRole("button", { name: "Sign out" }).click();
  await expect(
    page.getByRole("heading", { name: "Welcome back" }),
  ).toBeVisible();
  expect(pageErrors).toEqual([]);
});

test("admin site form validates input and persists all site settings", async ({
  page,
}) => {
  const pageErrors = collectPageErrors(page);
  await loginAdminThroughUi(page);

  await page.getByRole("button", { name: "New site" }).click();
  const createButton = page.getByRole("button", {
    name: "Create site",
    exact: true,
  });

  await createButton.click();
  await expect(page.getByText("Site name is required")).toBeVisible();

  const siteName = uniqueSuffix("E2E Site");
  const renamedSite = uniqueSuffix("Renamed Site");
  const slug = siteName.toLowerCase().replace(/[^a-z0-9]+/g, "-");
  await page.getByLabel("Site name").fill(siteName);
  await createButton.click();
  await expect(page.getByText("Site URL is required")).toBeVisible();

  await page.getByLabel("Site URL").fill(`https://${slug}.example.com`);
  await page.getByLabel("Max comment length").fill("0");
  await createButton.click();
  await expect(
    page.getByText("Max length must be a number greater than 0"),
  ).toBeVisible();

  await page.getByLabel("Max comment length").fill("1000");
  await page.getByLabel("Rate limit (seconds)").fill("-1");
  await createButton.click();
  await expect(
    page.getByText("Rate limit must be a number greater than or equal to 0"),
  ).toBeVisible();

  await page.getByLabel("Rate limit (seconds)").fill("0");
  await page.getByLabel("Allow private comments").uncheck();
  await page.getByRole("checkbox", { name: "❤️", exact: true }).uncheck();
  await createButton.click();

  const createdCard = siteCard(page, siteName);
  await expect(createdCard).toBeVisible();
  await expect(createdCard.getByText("Off")).toBeVisible();
  await expect(createdCard.getByText("1000")).toBeVisible();
  await expect(createdCard.getByText("👍 😄 🎉 👎")).toBeVisible();

  await createdCard.getByRole("button", { name: "Edit" }).click();
  const renamedSlug = renamedSite.toLowerCase().replace(/[^a-z0-9]+/g, "-");
  await createdCard.getByLabel("Site name").fill(renamedSite);
  await createdCard
    .getByLabel("Site URL")
    .fill(`https://${renamedSlug}.example.com`);
  await createdCard.getByLabel("Max comment length").fill("3210");
  await createdCard.getByLabel("Allow private comments").check();
  await createdCard.getByRole("checkbox", { name: "❤️", exact: true }).check();
  await createdCard.getByRole("button", { name: "Save settings" }).click();

  const updatedCard = siteCard(page, renamedSite);
  await expect(updatedCard).toBeVisible();
  await expect(updatedCard.getByText("3210")).toBeVisible();
  await expect(updatedCard.getByText("Off")).toHaveCount(0);
  for (const reaction of ALLOWED_REACTIONS) {
    await expect(updatedCard).toContainText(reaction);
  }
  expect(pageErrors).toEqual([]);
});

test("admin can edit role permissions, manage bindings and protect the last super admin", async ({
  page,
  request,
}) => {
  const pageErrors = collectPageErrors(page);
  const suffix = uniqueSuffix("bound");
  const email = `${suffix}@example.com`;
  const nickname = `Bound ${suffix}`;
  const registration = await request.post("/api/auth/register", {
    data: {
      email,
      password: "secret12345",
      nickname,
      website: "",
    },
  });
  expect(registration.ok()).toBeTruthy();

  const token = await adminToken(request);
  const usersResponse = await request.get("/api/admin/users", {
    headers: { Authorization: `Bearer ${token}` },
  });
  const usersBody = await usersResponse.json();
  const boundUser = usersBody.data.find(
    (user: { email: string }) => user.email === email,
  ) as { id: number } | undefined;
  expect(boundUser).toBeTruthy();

  await loginAdminThroughUi(page);
  await page.getByTestId("admin-tab-permissions").click();
  await expect(
    page.getByRole("heading", { name: "Permissions" }),
  ).toBeVisible();
  await expect(page.getByText("My global permissions")).toBeVisible();
  await expect(page.getByText("site.manage").first()).toBeVisible();

  const addBinding = page.getByRole("button", { name: "Add binding" });
  const userSelect = page.getByRole("combobox", { name: "User", exact: true });
  const roleSelect = page.getByRole("combobox", { name: "Role", exact: true });
  const scopeSelect = page.getByRole("combobox", {
    name: "Scope",
    exact: true,
  });
  const siteSelect = page.getByRole("combobox", { name: "Site", exact: true });
  await addBinding.click();
  await expect(page.getByText("Select a user")).toBeVisible();
  await userSelect.selectOption({ label: `${nickname} (${email})` });
  await addBinding.click();
  await expect(page.getByText("Select a role")).toBeVisible();
  await roleSelect.selectOption({ label: "moderator" });
  await scopeSelect.selectOption("site");
  await addBinding.click();
  await expect(page.getByText("Site bindings require a site")).toBeVisible();
  await siteSelect.selectOption({ label: "Default Site" });
  await addBinding.click();

  const createdBinding = page
    .getByTestId("user-role-binding-card")
    .filter({ hasText: "site:1" })
    .filter({ hasText: "moderator" });
  await expect(createdBinding).toBeVisible();
  await expect(createdBinding).toContainText(`User #${boundUser?.id}`);

  const moderatorCard = page.getByTestId("role-card-moderator");
  const siteManage = moderatorCard.getByRole("checkbox", {
    name: "site.manage",
  });
  await expect(siteManage).not.toBeChecked();
  await siteManage.click();
  await expect(siteManage).toBeChecked();
  await siteManage.click();
  await expect(siteManage).not.toBeChecked();

  await createdBinding.getByRole("button", { name: "Delete" }).click();
  await expect(
    page
      .getByTestId("user-role-binding-card")
      .filter({ hasText: "site:1" })
      .filter({ hasText: "moderator" }),
  ).toHaveCount(0);

  const superBinding = page
    .getByTestId("user-role-binding-card")
    .filter({ hasText: "super_admin" })
    .filter({ hasText: "global" })
    .first();
  await superBinding.getByRole("button", { name: "Delete" }).click();
  await expect(
    page.getByText("cannot remove the last global super_admin"),
  ).toBeVisible();
  await expect(superBinding).toBeVisible();
  expect(pageErrors).toEqual([]);
});

test("admin can manage OAuth providers and clients see enabled providers", async ({
  browser,
  page,
}) => {
  const pageErrors = collectPageErrors(page);
  await loginAdminThroughUi(page);
  await page.getByTestId("admin-tab-oauthProviders").click();
  await expect(
    page.getByRole("heading", { name: "OAuth providers" }),
  ).toBeVisible();

  const clientId = uniqueSuffix("client-id");
  const redirectUri = "http://localhost:7410/api/auth/oauth/github/callback";
  await page.getByRole("button", { name: "Add provider" }).click();
  const createButton = page.getByRole("button", {
    name: "Create",
    exact: true,
  });
  await createButton.click();
  await expect(page.getByText("Client ID is required")).toBeVisible();
  await page.getByLabel("Client ID").fill(clientId);
  await createButton.click();
  await expect(page.getByText("Client secret is required")).toBeVisible();
  await page.getByLabel("Client Secret").fill("client-secret");
  await createButton.click();
  await expect(page.getByText("Redirect URI is required")).toBeVisible();
  await page.getByLabel("Redirect URI").fill(redirectUri);
  await createButton.click();

  const githubCard = page
    .getByTestId("oauth-provider-card")
    .filter({ has: page.getByRole("heading", { name: "github" }) });
  await expect(githubCard).toBeVisible();
  await expect(githubCard).toContainText(clientId);
  await expect(githubCard).toContainText("Global");
  await githubCard.getByRole("button", { name: "Disable" }).click();
  await expect(
    githubCard.getByRole("button", { name: "Enable" }),
  ).toBeVisible();
  await githubCard.getByRole("button", { name: "Enable" }).click();
  await expect(
    githubCard.getByRole("button", { name: "Disable" }),
  ).toBeVisible();

  await page.getByRole("button", { name: "Add provider" }).click();
  await page.getByLabel("Client ID").fill(clientId);
  await page.getByLabel("Client Secret").fill("client-secret");
  await page.getByLabel("Redirect URI").fill(redirectUri);
  await createButton.click();
  await expect(
    page.getByText("oauth provider already exists for this scope"),
  ).toBeVisible();

  await page.getByLabel("Provider code").selectOption("qq");
  await page.getByLabel("Client ID").fill(uniqueSuffix("qq-client"));
  await page.getByLabel("Client Secret").fill("qq-secret");
  await page
    .getByLabel("Redirect URI")
    .fill("http://localhost:7410/api/auth/oauth/qq/callback");
  await createButton.click();
  const qqCard = page
    .getByTestId("oauth-provider-card")
    .filter({ has: page.getByRole("heading", { name: "qq" }) });
  await expect(qqCard).toBeVisible();

  const clientContext = await browser.newContext();
  const clientPage = await clientContext.newPage();
  await openClientPage(clientPage, `/__e2e/client/${uniqueSuffix("oauth")}`);
  await clientPage.getByRole("button", { name: "Sign in" }).click();
  await expect(
    clientPage.getByRole("button", { name: "Continue with GitHub" }),
  ).toBeVisible();
  await clientContext.close();
  expect(pageErrors).toEqual([]);
});

test("admin can manage LLM and Akismet moderation providers", async ({
  page,
  request,
}) => {
  const pageErrors = collectPageErrors(page);
  const site = await createSiteThroughApi(request, {
    ...DEFAULT_SITE_CONFIG,
    max_comment_length: 500,
  });
  await loginAdminThroughUi(page);
  await page.getByTestId("admin-tab-moderationProviders").click();
  await expect(
    page.getByRole("heading", { name: "Moderation providers" }),
  ).toBeVisible();

  await page.getByRole("button", { name: "Add moderator" }).click();
  const siteSelect = page.getByRole("combobox", { name: "Site", exact: true });
  const typeSelect = page.getByRole("combobox", { name: "Type", exact: true });
  await siteSelect.selectOption({ label: site.name });
  const createButton = page.getByRole("button", {
    name: "Create",
    exact: true,
  });
  await createButton.click();
  await expect(
    page.getByText("LLM moderation requires model, API base, and API key"),
  ).toBeVisible();
  await page.getByLabel("Model").fill("gpt-test");
  await page.getByLabel("API Base").fill("https://api.example.com/v1");
  await page.getByLabel("API Key").fill("sk-test");
  await page.getByLabel("Moderation rules").fill("reject spam");
  await createButton.click();

  const llmCard = page
    .getByTestId("moderation-provider-card")
    .filter({ hasText: site.name })
    .filter({ hasText: "LLM" });
  await expect(llmCard).toBeVisible();
  await expect(llmCard).toContainText("gpt-test · https://api.example.com/v1");
  await llmCard.getByRole("button", { name: "Edit" }).click();
  await llmCard.getByLabel("Model").fill("gpt-edited");
  await llmCard.getByRole("button", { name: "Save" }).click();
  const editedLlmCard = page
    .getByTestId("moderation-provider-card")
    .filter({ hasText: "gpt-edited" });
  await expect(editedLlmCard).toBeVisible();
  await editedLlmCard.getByRole("button", { name: "Disable" }).click();
  await expect(
    editedLlmCard.getByRole("button", { name: "Enable" }),
  ).toBeVisible();
  await editedLlmCard.getByRole("button", { name: "Enable" }).click();
  await expect(
    editedLlmCard.getByRole("button", { name: "Disable" }),
  ).toBeVisible();

  await page.getByRole("button", { name: "Add moderator" }).click();
  await siteSelect.selectOption({ label: site.name });
  await typeSelect.selectOption("akismet");
  await createButton.click();
  await expect(
    page.getByText("Akismet moderation requires API key and blog URL"),
  ).toBeVisible();
  await page.getByLabel("API Key").fill("akismet-key");
  await page.getByLabel("Blog URL").fill("https://blog.example.com");
  await page.getByLabel("Enable", { exact: true }).uncheck();
  await createButton.click();

  const akismetCard = page
    .getByTestId("moderation-provider-card")
    .filter({ hasText: site.name })
    .filter({ hasText: "AKISMET" });
  await expect(akismetCard).toBeVisible();
  await expect(akismetCard).toContainText("https://blog.example.com");
  await expect(
    akismetCard.getByRole("button", { name: "Enable" }),
  ).toBeVisible();
  await akismetCard.getByRole("button", { name: "Enable" }).click();
  await expect(
    akismetCard.getByRole("button", { name: "Disable" }),
  ).toBeVisible();
  expect(pageErrors).toEqual([]);
});

test("admin can view users and external identity tabs", async ({ page }) => {
  const pageErrors = collectPageErrors(page);
  await loginAdminThroughUi(page);

  await page.getByTestId("admin-tab-users").click();
  await expect(page.getByRole("heading", { name: "Users" })).toBeVisible();
  await expect(page.getByText(ADMIN_EMAIL)).toBeVisible();
  await expect(page.getByText("super_admin · global")).toBeVisible();

  await page.getByTestId("admin-tab-externalProviders").click();
  await expect(
    page.getByRole("heading", { name: "External identity providers" }),
  ).toBeVisible();
  await expect(page.getByText("Coming later")).toBeVisible();
  await expect(page.getByText(/No admin API yet/)).toBeVisible();
  expect(pageErrors).toEqual([]);
});

test("admin can filter comment statuses across all tabs", async ({
  page,
  request,
}) => {
  const pageErrors = collectPageErrors(page);
  const pagePath = `/__e2e/client/${uniqueSuffix("statuses")}`;
  const first = uniqueSuffix("Pending candidate");
  const second = uniqueSuffix("Spam candidate");
  const third = uniqueSuffix("Deleted candidate");
  await createCommentThroughApi(request, { content: first, pagePath });
  await createCommentThroughApi(request, { content: second, pagePath });
  await createCommentThroughApi(request, { content: third, pagePath });

  await loginAdminThroughUi(page);
  await page.getByTestId("admin-tab-comments").click();
  await expect(page.getByRole("heading", { name: "Comments" })).toBeVisible();
  await page.getByLabel("Page path").fill(pagePath);
  await page.getByRole("button", { name: "Refresh" }).click();
  await expect(adminCommentCard(page, first)).toBeVisible();

  await page.getByTestId("comment-tab-pending").click();
  await expect(
    page.getByText("No comments match the current filters."),
  ).toBeVisible();
  await page.getByTestId("comment-tab-all").click();

  const firstCard = adminCommentCard(page, first);
  const firstStatus = firstCard.getByLabel("Status");
  await firstStatus.selectOption("pending");
  await expect(firstStatus).toHaveValue("pending");
  await page.getByTestId("comment-tab-pending").click();
  await expect(adminCommentCard(page, first)).toBeVisible();
  await page.getByTestId("comment-tab-all").click();
  await firstStatus.selectOption("approved");
  await expect(firstStatus).toHaveValue("approved");
  await page.getByTestId("comment-tab-pending").click();
  await expect(adminCommentCard(page, first)).toHaveCount(0);
  await page.getByTestId("comment-tab-all").click();

  const secondCard = adminCommentCard(page, second);
  const secondStatus = secondCard.getByLabel("Status");
  await secondStatus.selectOption("spam");
  await expect(secondStatus).toHaveValue("spam");
  await page.getByTestId("comment-tab-spam").click();
  await expect(adminCommentCard(page, second)).toBeVisible();
  await page.getByTestId("comment-tab-all").click();

  const thirdCard = adminCommentCard(page, third);
  const thirdStatus = thirdCard.getByLabel("Status");
  await thirdStatus.selectOption("deleted");
  await expect(thirdStatus).toHaveValue("deleted");
  await page.getByTestId("comment-tab-deleted").click();
  await expect(adminCommentCard(page, third)).toBeVisible();
  expect(pageErrors).toEqual([]);
});

test("admin comment list paginates between pages", async ({
  page,
  request,
}) => {
  const pageErrors = collectPageErrors(page);
  const pagePath = `/__e2e/client/${uniqueSuffix("pagination")}`;
  for (let index = 0; index < 21; index += 1) {
    await createCommentThroughApi(request, {
      content: `Pagination comment ${index}`,
      pagePath,
    });
  }

  await loginAdminThroughUi(page);
  await page.getByTestId("admin-tab-comments").click();
  await page.getByLabel("Page path").fill(pagePath);
  await page.getByRole("button", { name: "Refresh" }).click();
  await expect(page.getByText("21 total, page 1 of 2")).toBeVisible();
  await expect(page.getByTestId("admin-comment-card")).toHaveCount(20);

  await page.getByTestId("comments-next-page").click();
  await expect(page.getByText("21 total, page 2 of 2")).toBeVisible();
  await expect(page.getByTestId("admin-comment-card")).toHaveCount(1);
  await page.getByTestId("comments-prev-page").click();
  await expect(page.getByText("21 total, page 1 of 2")).toBeVisible();
  await expect(page.getByTestId("admin-comment-card")).toHaveCount(20);
  expect(pageErrors).toEqual([]);
});

test("admin surfaces API errors on the sites page", async ({ page }) => {
  await page.route("**/api/sites", async (route) => {
    if (route.request().method() === "GET") {
      await route.fulfill({
        status: 500,
        contentType: "application/json",
        body: JSON.stringify({
          code: "internal_error",
          msg: "Sites backend unavailable",
          data: null,
        }),
      });
      return;
    }
    await route.continue();
  });
  await loginAdminThroughUi(page);
  await expect(page.getByText("Sites backend unavailable")).toBeVisible();
});

test("admin surfaces API load errors across tabs", async ({ page }) => {
  const pageErrors = collectPageErrors(page);
  await loginAdminThroughUi(page);

  await page.route(
    "**/api/admin/rbac/**",
    fulfillAdminError("Permissions backend unavailable"),
  );
  await page.getByTestId("admin-tab-permissions").click();
  await expect(page.getByText("Permissions backend unavailable")).toBeVisible();
  await page.unroute("**/api/admin/rbac/**");

  await page.route(
    "**/api/admin/users",
    fulfillAdminError("Users backend unavailable"),
  );
  await page.getByTestId("admin-tab-users").click();
  await expect(page.getByText("Users backend unavailable")).toBeVisible();
  await page.unroute("**/api/admin/users");

  await page.route(
    "**/api/admin/oauth/providers*",
    fulfillAdminError("OAuth backend unavailable"),
  );
  await page.getByTestId("admin-tab-oauthProviders").click();
  await expect(page.getByText("OAuth backend unavailable")).toBeVisible();
  await page.unroute("**/api/admin/oauth/providers*");

  await page.route(
    "**/api/admin/moderation/providers*",
    fulfillAdminError("Moderation backend unavailable"),
  );
  await page.getByTestId("admin-tab-moderationProviders").click();
  await expect(page.getByText("Moderation backend unavailable")).toBeVisible();
  await page.unroute("**/api/admin/moderation/providers*");
  expect(pageErrors).toEqual([]);
});

test("admin surfaces comment status update failures and recovers on refresh", async ({
  page,
  request,
}) => {
  const pageErrors = collectPageErrors(page);
  const pagePath = `/__e2e/client/${uniqueSuffix("update-error")}`;
  const content = uniqueSuffix("Update failure candidate");
  await createCommentThroughApi(request, { content, pagePath });
  await page.route("**/api/admin/comments/*", async (route) => {
    if (route.request().method() === "PATCH") {
      await fulfillAdminError("Status update failed")(route);
      return;
    }
    await route.continue();
  });

  await loginAdminThroughUi(page);
  await page.getByTestId("admin-tab-comments").click();
  await expect(page.getByRole("heading", { name: "Comments" })).toBeVisible();
  await page.getByLabel("Page path").fill(pagePath);
  await page.getByRole("button", { name: "Refresh" }).click();
  const card = adminCommentCard(page, content);
  await expect(card).toBeVisible();
  const statusSelect = card.getByLabel("Status");
  const initialStatus = await statusSelect.inputValue();
  await statusSelect.selectOption("spam");
  await expect(page.getByText("Status update failed")).toBeVisible();
  await expect(statusSelect).toHaveValue(initialStatus);

  await page.getByRole("button", { name: "Refresh" }).click();
  const reloaded = adminCommentCard(page, content);
  await expect(reloaded).toBeVisible();
  await expect(reloaded.getByLabel("Status")).toBeEnabled();
  expect(pageErrors).toEqual([]);
});

test("guest can comment, react, reply and control private visibility in the widget", async ({
  browser,
  page,
}) => {
  const pageErrors = collectPageErrors(page);
  const pagePath = `/__e2e/client/${uniqueSuffix("guest")}`;
  await openClientPage(page, pagePath);
  await expect(page.getByText("0 comments")).toBeVisible();
  await expect(page.locator('textarea[name="content"]')).toBeVisible();
  await page.getByRole("button", { name: "Be the first." }).click();
  await expect(page.locator('textarea[name="content"]')).toBeFocused();

  await fillGuestIdentity(page, "Guest Alice");
  await sendComment(page, "Hello from UI E2E");
  await expect(page.getByText("1 comments")).toBeVisible();

  const pageReaction = page
    .locator('button[aria-label="React 👍"]:not([aria-pressed="true"])')
    .first();
  await pageReaction.click();
  await expect(
    page.locator('button[aria-label="React 👍"][aria-pressed="true"]').first(),
  ).toBeVisible();
  await expect(
    page.locator('button[aria-label="React 👍"]').first(),
  ).toContainText("1");

  await page.getByRole("button", { name: "Private comment" }).click();
  await expect(
    page.getByRole("button", { name: "Turn off Private comment" }),
  ).toHaveAttribute("aria-pressed", "true");
  await sendComment(page, "Private guest note");

  const otherContext = await browser.newContext();
  const otherPage = await otherContext.newPage();
  await openClientPage(otherPage, pagePath);
  await expect(
    otherPage.locator(".comment-content", { hasText: "Hello from UI E2E" }),
  ).toBeVisible();
  await expect(
    otherPage.locator(".comment-content", { hasText: "Private guest note" }),
  ).toHaveCount(0);
  await otherContext.close();

  const rootCard = commentCard(page, "Hello from UI E2E");
  await rootCard.hover();
  await rootCard.getByRole("button", { name: "Reply" }).click();
  const replyArea = rootCard.locator('textarea[name="content"]');
  await expect(replyArea).toBeVisible();
  await replyArea.fill("Reply from UI E2E");
  await rootCard.getByRole("button", { name: "Send", exact: true }).click();
  await expect(
    page.locator(".comment-content", { hasText: "Reply from UI E2E" }),
  ).toBeVisible();

  expect(pageErrors).toEqual([]);
});

test("guest can restore drafts, post anonymous comments and react from cards", async ({
  page,
}) => {
  const pageErrors = collectPageErrors(page);
  const pagePath = `/__e2e/client/${uniqueSuffix("draft")}`;
  await openClientPage(page, pagePath);
  const contentArea = page.locator('textarea[name="content"]').first();
  await contentArea.fill("Draft survives reload");
  await page.reload();
  await expect(contentArea).toHaveValue("Draft survives reload");

  await fillGuestIdentity(page, "Draft");
  await contentArea.fill("Anonymous guest comment");
  await page.getByRole("button", { name: "Anonymous comment" }).click();
  await expect(
    page.getByRole("button", { name: "Turn off Anonymous comment" }),
  ).toHaveAttribute("aria-pressed", "true");
  await page.getByRole("button", { name: "Send", exact: true }).click();

  const card = commentCard(page, "Anonymous guest comment");
  await expect(card).toBeVisible();
  await expect(card).toContainText("匿名");
  await expect(card).not.toContainText("Draft Guest");
  await expect(contentArea).toHaveValue("");

  await card.hover();
  const reactButton = card.getByRole("button", { name: "React 👍" });
  await expect(reactButton).toBeVisible();
  await reactButton.click();
  await expect(reactButton).toHaveAttribute("aria-pressed", "true");

  await card.hover();
  await expect(
    card.getByRole("button", { name: "Delete comment" }),
  ).toHaveCount(0);
  await expect(card.getByRole("button", { name: "Pin comment" })).toHaveCount(
    0,
  );
  expect(pageErrors).toEqual([]);
});

test("client auth dialog shows validation and server errors", async ({
  page,
}) => {
  const pageErrors = collectPageErrors(page);
  await openClientPage(page, `/__e2e/client/${uniqueSuffix("auth-errors")}`);
  await page.getByRole("button", { name: "Sign in" }).click();
  const dialog = page.getByRole("dialog");
  await dialog.getByPlaceholder("Email").fill(ADMIN_EMAIL);
  await dialog.getByPlaceholder("Password", { exact: true }).fill("wrong");
  await dialog.getByRole("button", { name: "Sign in", exact: true }).click();
  await expect(dialog.getByText("Invalid email or password")).toBeVisible();

  await dialog.getByRole("button", { name: "Sign up" }).click();
  await dialog
    .getByPlaceholder("Email")
    .fill(`${uniqueSuffix("mismatch")}@example.com`);
  await dialog
    .getByPlaceholder("Password", { exact: true })
    .fill("secret12345");
  await dialog.getByPlaceholder("Confirm password").fill("different123");
  await dialog.getByPlaceholder("Nickname").fill("Mismatch User");
  await dialog
    .getByPlaceholder("Website: https://www.example.com")
    .fill("https://user.example.com");
  await dialog.getByRole("button", { name: "Sign up" }).click();
  await expect(dialog.getByText("Passwords do not match")).toBeVisible();

  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();

  await page.getByRole("button", { name: "Sign in" }).click();
  await expect(dialog).toBeVisible();
  await page
    .getByRole("button", { name: "Close login dialog" })
    .click({ position: { x: 5, y: 5 } });
  await expect(dialog).toBeHidden();
  expect(pageErrors).toEqual([]);
});

test("client user can sign up, sign in, comment and sign out", async ({
  page,
}) => {
  const pageErrors = collectPageErrors(page);
  const pagePath = `/__e2e/client/${uniqueSuffix("auth")}`;
  const email = `${uniqueSuffix("user")}@example.com`;
  const nickname = uniqueSuffix("E2E User");
  await openClientPage(page, pagePath);

  await page.getByRole("button", { name: "Sign in" }).click();
  const dialog = page.getByRole("dialog");
  await expect(
    dialog.getByRole("heading", { name: "Welcome back" }),
  ).toBeVisible();
  await dialog.getByRole("button", { name: "Sign up" }).click();
  await expect(
    dialog.getByRole("heading", { name: "Create an account" }),
  ).toBeVisible();

  await dialog.getByPlaceholder("Email").fill(email);
  await dialog
    .getByPlaceholder("Password", { exact: true })
    .fill("secret12345");
  await dialog.getByPlaceholder("Confirm password").fill("secret12345");
  await dialog.getByPlaceholder("Nickname").fill(nickname);
  await dialog
    .getByPlaceholder("Website: https://www.example.com")
    .fill("https://user.example.com");
  await dialog.getByRole("button", { name: "Sign up" }).click();
  await expect(
    dialog.getByText("Account created, please sign in"),
  ).toBeVisible();

  await dialog.getByRole("button", { name: "Back to sign in" }).click();
  await dialog.getByPlaceholder("Email").fill(email);
  await dialog
    .getByPlaceholder("Password", { exact: true })
    .fill("secret12345");
  await dialog.getByRole("button", { name: "Sign in", exact: true }).click();

  await expect(dialog).toBeHidden();
  await expect(page.getByText(nickname)).toBeVisible();
  await expect(page.getByText(email)).toBeVisible();

  await sendComment(page, "Signed-in comment from UI E2E");
  const card = commentCard(page, "Signed-in comment from UI E2E");
  await expect(card).toBeVisible();
  await expect(card).toContainText(nickname);

  await card.hover();
  await card.getByRole("button", { name: "Delete comment" }).click();
  const deleteConfirm = page.getByRole("group", {
    name: "Delete this comment?",
  });
  await expect(deleteConfirm).toBeVisible();
  await deleteConfirm.getByRole("button", { name: "Cancel" }).click();
  await expect(deleteConfirm).toHaveCount(0);
  await expect(card).toBeVisible();
  await card.getByRole("button", { name: "Delete comment" }).click();
  await deleteConfirm
    .getByRole("button", { name: "Delete", exact: true })
    .click();
  await expect(commentCards(page, "Signed-in comment from UI E2E")).toHaveCount(
    0,
  );
  await expect(page.getByText("0 comments")).toBeVisible();

  await page.getByRole("button", { name: "Sign out" }).click();
  await expect(page.getByPlaceholder("nickname")).toBeVisible();
  await expect(page.getByRole("button", { name: "Sign in" })).toBeVisible();
  expect(pageErrors).toEqual([]);
});

test("signed-in user can post private and anonymous comments with proper visibility", async ({
  browser,
  page,
  request,
}) => {
  const pageErrors = collectPageErrors(page);
  const suffix = uniqueSuffix("private-user");
  const email = `${suffix}@example.com`;
  const nickname = `Private ${suffix}`;
  const registration = await request.post("/api/auth/register", {
    data: {
      email,
      password: "secret12345",
      nickname,
      website: "https://user.example.com",
    },
  });
  expect(registration.ok()).toBeTruthy();

  const pagePath = `/__e2e/client/${uniqueSuffix("private")}`;
  await openClientPage(page, pagePath);
  await page.getByRole("button", { name: "Sign in" }).click();
  const dialog = page.getByRole("dialog");
  await dialog.getByPlaceholder("Email").fill(email);
  await dialog
    .getByPlaceholder("Password", { exact: true })
    .fill("secret12345");
  await dialog.getByRole("button", { name: "Sign in", exact: true }).click();
  await expect(dialog).toBeHidden();
  await expect(page.getByText(nickname)).toBeVisible();

  await sendComment(page, "Public signed-in comment");
  await page.getByRole("button", { name: "Private comment" }).click();
  await expect(
    page.getByRole("button", { name: "Turn off Private comment" }),
  ).toHaveAttribute("aria-pressed", "true");
  await sendComment(page, "Private signed-in comment");
  const privateCard = commentCard(page, "Private signed-in comment");
  await expect(privateCard.locator('[title="Private comment"]')).toBeVisible();

  await page.getByRole("button", { name: "Anonymous comment" }).click();
  await expect(
    page.getByRole("button", { name: "Turn off Anonymous comment" }),
  ).toHaveAttribute("aria-pressed", "true");
  await sendComment(page, "Anonymous signed-in comment");
  const anonCard = commentCard(page, "Anonymous signed-in comment");
  await expect(anonCard).toBeVisible();
  await expect(anonCard).toContainText("匿名");
  await expect(anonCard).not.toContainText(nickname);
  await expect(
    page.getByRole("button", { name: "Anonymous comment" }),
  ).toHaveAttribute("aria-pressed", "false");

  const otherContext = await browser.newContext();
  const otherPage = await otherContext.newPage();
  await openClientPage(otherPage, pagePath);
  await expect(
    otherPage.locator(".comment-content", {
      hasText: "Public signed-in comment",
    }),
  ).toBeVisible();
  await expect(
    otherPage.locator(".comment-content", {
      hasText: "Private signed-in comment",
    }),
  ).toHaveCount(0);
  await expect(
    otherPage.locator(".comment-content", {
      hasText: "Anonymous signed-in comment",
    }),
  ).toBeVisible();
  const otherAnonCard = otherPage
    .getByTestId("comment-card")
    .filter({
      has: otherPage.locator(".comment-content", {
        hasText: "Anonymous signed-in comment",
      }),
    })
    .first();
  await expect(otherAnonCard).toContainText("匿名");
  await expect(otherAnonCard).not.toContainText(nickname);
  await otherContext.close();
  expect(pageErrors).toEqual([]);
});

test("admin can pin and unpin comments from the client widget", async ({
  page,
}) => {
  const pageErrors = collectPageErrors(page);
  const pagePath = `/__e2e/client/${uniqueSuffix("sticky")}`;
  await openClientPage(page, pagePath);
  await page.getByRole("button", { name: "Sign in" }).click();
  const dialog = page.getByRole("dialog");
  await dialog.getByPlaceholder("Email").fill(ADMIN_EMAIL);
  await dialog
    .getByPlaceholder("Password", { exact: true })
    .fill(ADMIN_PASSWORD);
  await dialog.getByRole("button", { name: "Sign in", exact: true }).click();
  await expect(dialog).toBeHidden();

  await sendComment(page, "Pinnable admin comment");
  const card = commentCard(page, "Pinnable admin comment");
  await card.hover();
  await card.getByRole("button", { name: "Pin comment" }).click();
  await expect(card.getByRole("button", { name: "Unpin" })).toBeVisible();
  await card.hover();
  await card.getByRole("button", { name: "Unpin" }).click();
  await expect(card.getByRole("button", { name: "Pin comment" })).toBeVisible();
  expect(pageErrors).toEqual([]);
});

test("client surfaces the missing site configuration error", async ({
  page,
}) => {
  const pageErrors = collectPageErrors(page);
  await openClientPage(page, `/__e2e/client/${uniqueSuffix("no-site")}`, 1, {
    omitSiteId: true,
  });
  await expect(page.getByText("0 comments")).toBeVisible();
  await fillGuestIdentity(page, "NoSite");
  await submitMainComment(page, "Cannot submit without site config");
  await expect(
    page.getByText("Site config is missing, comments cannot be posted yet"),
  ).toBeVisible();
  await expect(page.locator(".comment-content")).toHaveCount(0);
  expect(pageErrors).toEqual([]);
});

test("client form honors site config, validates length and rate limits while admin bypasses them", async ({
  page,
  request,
}) => {
  const pageErrors = collectPageErrors(page);
  const site = await createSiteThroughApi(request, {
    allow_anonymous: false,
    allow_private: false,
    max_comment_length: 10,
    comment_limit_seconds: 60,
    allowed_reactions: ["👍"],
  });
  await openClientPage(
    page,
    `/__e2e/client/${uniqueSuffix("limits")}`,
    site.id,
  );
  await expect(
    page.getByRole("button", { name: "Anonymous comment" }),
  ).toHaveCount(0);
  await expect(
    page.getByRole("button", { name: "Private comment" }),
  ).toHaveCount(0);
  await expect(page.getByRole("button", { name: "React 👍" })).toBeVisible();
  await expect(page.getByRole("button", { name: "React ❤️" })).toHaveCount(0);

  const contentArea = page.locator('textarea[name="content"]').first();
  await expect(contentArea).toHaveAttribute("maxlength", "10");
  await contentArea.fill("12345678901");
  await expect(contentArea).toHaveValue("1234567890");
  await contentArea.evaluate((element) => element.removeAttribute("maxlength"));

  await fillGuestIdentity(page, "Limit");
  await submitMainComment(page, "12345678901");
  await expect(page.getByText("comment too long")).toBeVisible();

  await submitMainComment(page, "ok");
  await expect(page.getByText("The comment is too fast.")).toBeVisible();

  await page.getByRole("button", { name: "Sign in" }).click();
  const dialog = page.getByRole("dialog");
  await dialog.getByPlaceholder("Email").fill(ADMIN_EMAIL);
  await dialog
    .getByPlaceholder("Password", { exact: true })
    .fill(ADMIN_PASSWORD);
  await dialog.getByRole("button", { name: "Sign in", exact: true }).click();
  await expect(dialog).toBeHidden();
  await expect(page.getByText(ADMIN_EMAIL)).toBeVisible();

  await sendComment(page, "admin bypass");
  await expect(
    page.locator(".comment-content", { hasText: "admin bypass" }),
  ).toBeVisible();
  await page.getByRole("button", { name: "Sign out" }).click();
  await expect(page.getByPlaceholder("nickname")).toBeVisible();
  expect(pageErrors).toEqual([]);
});

test("client supports sorting, loading more replies and infinite scroll pagination", async ({
  page,
  request,
}) => {
  const pageErrors = collectPageErrors(page);
  const pagePath = `/__e2e/client/${uniqueSuffix("feed")}`;
  let newestRootId = 0;
  for (let index = 0; index <= 10; index += 1) {
    const root = await createCommentThroughApi(request, {
      content: `Paging root ${index}`,
      pagePath,
    });
    if (index === 10) {
      newestRootId = root.id;
    }
  }
  for (let index = 1; index <= 4; index += 1) {
    await createCommentThroughApi(request, {
      content: `Reply number ${index}`,
      pagePath,
      parentId: newestRootId,
    });
  }

  await openClientPage(page, pagePath);
  await expect(page.getByText("11 comments")).toBeVisible();
  const newestCard = commentCard(page, "Paging root 10");
  await expect(newestCard).toBeVisible();
  await expect(
    newestCard.locator(".comment-content", { hasText: "Reply number 3" }),
  ).toBeVisible();
  await newestCard.getByRole("button", { name: "Load more replies" }).click();
  await expect(
    newestCard.locator(".comment-content", { hasText: "Reply number 4" }),
  ).toBeVisible();

  await page.getByTestId("sort-created_asc").click();
  await expect(page.getByTestId("sort-created_asc")).toHaveAttribute(
    "aria-pressed",
    "true",
  );
  await expect(page.locator(".comment-content").first()).toHaveText(
    "Paging root 0",
  );

  await page.evaluate(() => {
    window.scrollTo(0, document.body.scrollHeight);
  });
  await expect(commentCard(page, "Paging root 10")).toBeVisible();
  expect(pageErrors).toEqual([]);
});

test("client follows host language and theme, including mobile viewport", async ({
  page,
}) => {
  const pageErrors = collectPageErrors(page);
  await page.setViewportSize({ width: 390, height: 844 });
  await openClientPage(
    page,
    `/__e2e/client/${uniqueSuffix("zh-dark")}`,
    DEFAULT_SITE_ID,
    { lang: "zh-CN", dark: true },
  );
  await expect(page.getByText("0 条评论")).toBeVisible();
  await expect(page.locator("#root")).toHaveClass(/yo-dark/);

  await page.evaluate(() => {
    document.documentElement.dataset.theme = "light";
  });
  await expect(page.locator("#root")).not.toHaveClass(/yo-dark/);

  await page.evaluate(() => {
    document.documentElement.lang = "en";
  });
  await expect(page.getByText("0 comments")).toBeVisible();
  expect(pageErrors).toEqual([]);
});

test("signed-in admin gets a shortcut to the built-in admin panel", async ({
  page,
}) => {
  const pageErrors = collectPageErrors(page);
  await openClientPage(page, `/__e2e/client/${uniqueSuffix("admin-entry")}`);
  await page.getByRole("button", { name: "Sign in" }).click();
  const dialog = page.getByRole("dialog");
  await dialog.getByPlaceholder("Email").fill(ADMIN_EMAIL);
  await dialog
    .getByPlaceholder("Password", { exact: true })
    .fill(ADMIN_PASSWORD);
  await dialog.getByRole("button", { name: "Sign in", exact: true }).click();
  await expect(page.getByRole("button", { name: "Sign out" })).toBeVisible();

  const adminLink = page.getByRole("link", { name: "Admin panel" });
  await expect(adminLink).toHaveAttribute("href", `${E2E_BASE_URL}/admin`);

  const [adminPage] = await Promise.all([
    page.context().waitForEvent("page"),
    adminLink.click(),
  ]);
  await expect(adminPage).toHaveURL(`${E2E_BASE_URL}/admin`);
  await expect(adminPage.getByText("Signed in as")).toBeVisible();
  await expect(adminPage.getByRole("heading", { name: "Sites" })).toBeVisible();
  expect(pageErrors).toEqual([]);
});

test("regular signed-in users do not see the admin shortcut", async ({
  page,
  request,
}) => {
  const email = `${uniqueSuffix("regular")}@example.com`;
  const register = await request.post("/api/auth/register", {
    data: {
      email,
      password: ADMIN_PASSWORD,
      nickname: "Regular User",
      website: "",
    },
  });
  expect(register.ok()).toBeTruthy();

  await openClientPage(page, `/__e2e/client/${uniqueSuffix("regular")}`);
  await page.getByRole("button", { name: "Sign in" }).click();
  const dialog = page.getByRole("dialog");
  await dialog.getByPlaceholder("Email").fill(email);
  await dialog
    .getByPlaceholder("Password", { exact: true })
    .fill(ADMIN_PASSWORD);
  await dialog.getByRole("button", { name: "Sign in", exact: true }).click();
  await expect(page.getByRole("button", { name: "Sign out" })).toBeVisible();
  await expect(page.getByRole("link", { name: "Admin panel" })).toHaveCount(0);
});
