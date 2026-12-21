# Migrations

数据库迁移由独立 crate `migration` 管理，使用 SQLx 的迁移器（记录表 `_sqlx_migrations`）。
每个迁移同时提供 SQLite / MySQL / PostgreSQL 三套 SQL；运行时根据 `DATABASE_URL` 选择对应的池并执行。

- 应用所有待执行迁移：

  ```sh
  cargo run -- migrate
  ```

- 启动时默认自动执行迁移；`YOIN_MIGRATE=0` 可跳过启动迁移，改由部署阶段执行 `yoin migrate`。

- 从旧 SeaORM 版本升级时，如果数据库里存在 `seaql_migrations`，迁移器会自动把其中已应用的版本作为基线，不会重复执行建表或加列语句。

- 新增迁移：在 `migration/src/` 中添加一个带版本号、描述和三种后端 SQL 的模块，并在 `migration/src/lib.rs` 的 `MIGRATIONS` 中登记。模型用到的枚举在 `migration::enums`。
