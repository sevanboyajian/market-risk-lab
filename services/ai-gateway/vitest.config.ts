import { defineConfig } from "vitest/config";

// Mirror wrangler's Text rule so tests import the same lesson Markdown.
export default defineConfig({
  plugins: [
    {
      name: "markdown-as-text",
      transform(code, id) {
        if (id.endsWith(".md")) {
          return { code: `export default ${JSON.stringify(code)};`, map: null };
        }
        return undefined;
      },
    },
  ],
  test: { environment: "node", include: ["test/**/*.test.ts"] },
});
