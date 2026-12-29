import { defineConfig } from "vite";

// The service worker has its own build (D-53): one file with no import, so it
// registers as a classic script also when it shares modules with the pages.
export default defineConfig({
  build: {
    // The build of the pages runs first and owns dist/ and the files of public/.
    emptyOutDir: false,
    copyPublicDir: false,
    rolldownOptions: {
      input: "src/sw/sw.ts",
      output: { format: "iife", entryFileNames: "sw.js" },
    },
  },
});
