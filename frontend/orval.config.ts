import { defineConfig } from "orval";

export default defineConfig({
  api: {
    // Written by ../update_api.sh (backend `openapi` command).
    input: "./openapi.json",

    output: {
      target: "./src/api/generated.ts",
      client: "fetch",
      baseUrl: "",
    },
  },
});
