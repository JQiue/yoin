import { copyFileSync, mkdirSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

import preact from "@preact/preset-vite";
import { defineConfig, type Plugin } from "vite";

const uiDir = path.dirname(fileURLToPath(import.meta.url));

const targets = {
  client: {
    entry: "src/client/index.tsx",
    global: "YoinClient",
    fileName: "client.js",
    dts: "src/client/index.d.ts",
    outDir: "dist/client",
  },
  admin: {
    entry: "src/admin/index.tsx",
    global: "YoinAdmin",
    fileName: "admin.js",
    dts: "src/admin/index.d.ts",
    outDir: "dist/admin",
  },
} as const;

type Target = (typeof targets)[keyof typeof targets];

function targetFor(mode: string): Target {
  return targets[mode as keyof typeof targets] ?? targets.client;
}

/** Inlines the single extracted CSS asset into the entry bundle. */
function inlineCss(): Plugin {
  return {
    name: "yoin-inline-css",
    enforce: "post",
    generateBundle(_options, bundle) {
      for (const [fileName, item] of Object.entries(bundle)) {
        if (item.type !== "asset" || !fileName.endsWith(".css")) {
          continue;
        }
        const css =
          typeof item.source === "string"
            ? item.source
            : new TextDecoder().decode(item.source);
        delete bundle[fileName];
        for (const chunk of Object.values(bundle)) {
          if (chunk.type === "chunk" && chunk.isEntry) {
            chunk.code = `(function(){if(typeof document!=="undefined"){var s=document.createElement("style");s.textContent=${JSON.stringify(css)};document.head.appendChild(s);}})();\n${chunk.code}`;
          }
        }
      }
    },
  };
}

/** Copies the public type declaration next to the built bundle. */
function copyDts(from: string, to: string): Plugin {
  return {
    name: "yoin-copy-dts",
    apply: "build",
    closeBundle() {
      const destination = path.resolve(uiDir, to);
      mkdirSync(path.dirname(destination), { recursive: true });
      copyFileSync(path.resolve(uiDir, from), destination);
    },
  };
}

export default defineConfig(({ mode }) => {
  const target = targetFor(mode);
  return {
    plugins: [
      preact(),
      inlineCss(),
      copyDts(target.dts, `${target.outDir}/index.d.ts`),
    ],
    resolve: {
      alias: {
        "@": path.resolve(uiDir, "src"),
      },
    },
    server: {
      strictPort: true,
      proxy: {
        "/api": "http://127.0.0.1:7410",
      },
    },
    build: {
      outDir: target.outDir,
      emptyOutDir: true,
      target: "es2020",
      copyPublicDir: false,
      cssCodeSplit: false,
      lib: {
        entry: path.resolve(uiDir, target.entry),
        name: target.global,
        formats: ["iife"],
        fileName: () => target.fileName,
      },
      rollupOptions: {
        output: {
          exports: "default",
        },
      },
    },
  };
});
