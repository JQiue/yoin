# 代码结构与请求链路

## 按业务领域组织

代码按业务领域放在 `src/domains/<domain>/`，基础设施放在 `src/shared/`。每个领域内部保留自己的分层：

| 文件/目录 | 职责 |
| --- | --- |
| `handler.rs`（`admin.rs`） | HTTP 载荷、Axum extractor、`ApiResponse`，保持薄 |
| `service.rs` | 业务规则、场所内的权限检查（通过 `RbacService`）、JWT/审核编排 |
| `repository.rs` + `repository/` | 只用 SQLx，返回 `Result<_, sqlx::Error>`，错误用 `.with_op("...")` 包装 |
| `model.rs` + `model/` | 与 SQL 表结构对应的行模型 + 领域内请求/响应类型 |
| `src/shared/` | config、db/SQLx 辅助、error/response、extractor、guest id、限流器原语、分页、静态资源、健康检查 |

业务领域：

- `identity`：用户、注册登录、个人资料、OAuth Provider 管理、OAuth 登录/注册和 OAuth 客户端；
- `site`：站点 CRUD、公开配置、进程内站点配置缓存；
- `rbac`：统一授权边界（`RbacService`）、RBAC 引导、权限/角色定义、角色权限与绑定管理；
- `moderation`：审核 Provider 配置与可插拔审核实现（LLM、noop）；
- `comment`：评论、回复、可见性、限流、评论审核队列与后台管理接口；
- `reaction`：反应 upsert/列表/汇总；
- `subscription`：评论订阅路由与类型（service 当前仍是 TODO）。

请求流向：`handler` → `state.services.<domain>` → 领域 repository → model。**handler 里不写 SQLx 查询，也不直接做权限判断。** 权限统一由领域服务调用 `RbacService` 完成。后台路由仍统一注册在 `src/app.rs` 的 `/admin/*` 下，但不单独作为一个业务领域。

`AppState` 只保存 `jwt_key` 和 `Services` 集合：站点配置缓存归 `SiteService`，评论限流器归 `CommentService`，访客标识归 `src/shared/guest.rs`；不再维护并行于 RBAC 的 `AppState.is_admin` 缓存。

路由统一挂在 `/api` 下（`src/app.rs`），静态资源是 `/static/client.js`、`/static/admin.js`。

## 一条评论的生命周期

以 `POST /api/comments` 为例：

1. **门禁**（`CommentService`）：非超级管理员要过三道——匿名/私密是否被站点允许、发帖频率（按「站点 + 用户 id 或来源 IP」）、正文长度上限；站点配置从 `SiteService` 的缓存读取，超级管理员判断走 `RbacService`；
2. **归属与派生**（`CommentService`）：带 `parent_id` 时校验父评论同站点同页面、未被删除/判垃圾、当前访客可见，并由父评论推出 `thread_id`；
3. **初始状态**：站点存在启用的审核提供商 → `Pending`，否则 `Approved`；
4. **异步审核**：有提供商时 `tokio::spawn` 调用审核（LLM 的 allow/review/reject 分别映射为 approved/pending/spam），回写用 `update_status_if_pending`——人工已经处理过的不被覆盖；
5. **投影**：`CommentView` 会按查看者身份裁剪——匿名评论对无权限者隐藏身份字段，`can_delete` 看作者、`can_pin` 看站点 `site.manage` 且必须是顶层评论；列表的反应摘要由 handler 组合 `ReactionService` 挂接，评论领域本身不反向依赖反应领域。

前台的评论列表查询固定只取 `Approved`，私密评论再按「作者本人 / 站点管理权限」过滤。反应目标校验则调用 `CommentService` 暴露的可见性接口，而不是直接查询评论仓储。

## 首次运行的引导

- 第一个注册的账号会在 `users` 里创建，同时 `ensure_super_admin_binding` 给它全局 `super_admin`，并创建默认站点；
- 权限码与系统角色在启动时幂等引导（`src/domains/rbac/`），重复启动不会重复创建；
- 最后一个全局 `super_admin` 受保护，不能被降级或删除绑定。

## 进程内状态

- 评论限流器与站点配置缓存都是**进程内**的 mutex/hashmap，分别归 `CommentService` 和 `SiteService`（`src/shared/rate_limit.rs`、`src/domains/site/service.rs`）。多实例部署时它们不共享，审核与限流的判断会各算各的；
- `main` 把数据库连接 `Box::leak` 成 `'static` 传给仓库层，进程生命周期内不释放；
- CORS 目前是宽松策略（`Access-Control-Allow-Origin: *`），配合前端使用非凭据请求，因此跨域嵌入可用。

## 前端

`ui/` 是独立的 npm 包，产物有两个入口（widget 与 admin），共享 `ui/src/shared/`。两条约定值得记住：

- 所有样式被 `postcss-prefix-selector` 统一加上 `[data-yoin]` 前缀，因此组件的 CSS 不会影响宿主页面；
- 尺寸 token 与评论正文样式被固定成 px（而不是 Tailwind 默认的 rem），这样宿主页面调整根字号也不会把组件缩小。

细节见[组件接口与嵌入细节](widget.md)。

## 已知的坑

- `OptionnalAuth` 是**故意**的拼写，不要"顺手修"；
- `TESTING.md` 里的目录结构与命令已经过期，以 `cargo test --all-features` 为准；
- 根 `README.md` 是占位文件，产品状态看 `CHANGELOG.md`。
