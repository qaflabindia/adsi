import esbuild from "esbuild";
import esbuildSvelte from "esbuild-svelte";
import { sveltePreprocess } from "svelte-preprocess";
import fs from "node:fs";
import path from "node:path";

const watch = process.argv.includes("--watch");
const distDir = path.resolve("dist");
fs.mkdirSync(path.join(distDir, "assets"), { recursive: true });
fs.copyFileSync(path.resolve("index.html"), path.join(distDir, "index.html"));

const options = {
  entryPoints: ["src/main.ts"],
  bundle: true,
  outfile: "dist/assets/bundle.js",
  format: "esm",
  sourcemap: true,
  mainFields: ["svelte", "browser", "module", "main"],
  conditions: ["svelte", "browser"],
  plugins: [
    esbuildSvelte({
      preprocess: sveltePreprocess(),
    }),
  ],
};

if (watch) {
  const ctx = await esbuild.context(options);
  await ctx.watch();
  console.log("Watching Svelte interface with esbuild...");
} else {
  await esbuild.build(options);
  console.log("Built Svelte interface -> dist/");
}
