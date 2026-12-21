use std::{env, process::Command};

use tracing::{Level, info};
use tracing_subscriber::FmtSubscriber;

fn main() {
  println!("cargo:rerun-if-changed=build.rs");
  println!("cargo:rerun-if-changed=ui/package.json");
  println!("cargo:rerun-if-changed=ui/pnpm-lock.yaml");
  println!("cargo:rerun-if-changed=ui/tsconfig.json");
  println!("cargo:rerun-if-changed=ui/vite.config.ts");
  println!("cargo:rerun-if-changed=ui/postcss.config.ts");
  println!("cargo:rerun-if-changed=ui/.oxlintrc.json");
  println!("cargo:rerun-if-changed=ui/.oxfmtrc.json");
  println!("cargo:rerun-if-changed=ui/src");
  println!("cargo:rerun-if-env-changed=YOIN_SKIP_UI_BUILD");

  let subscriber = FmtSubscriber::builder()
    .with_max_level(Level::INFO)
    .finish();
  tracing::subscriber::set_global_default(subscriber).expect("Failed to set default subscriber");
  if env::var("YOIN_SKIP_UI_BUILD").is_ok_and(|v| v == "1") {
    info!("skip ui build");
    return;
  }
  info!("build ui project");
  let cmd = if cfg!(windows) { "npm.cmd" } else { "npm" };
  let status = Command::new(cmd)
    .args(["run", "build"])
    .current_dir("ui")
    .status()
    .expect("npm run command failed");

  if !status.success() {
    panic!("npm run command failed");
  }
}
