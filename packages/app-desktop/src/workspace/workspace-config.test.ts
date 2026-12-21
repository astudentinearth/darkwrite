import { validateSchema, WorkspaceConfigSchema } from "@darkwrite/common";
import { WorkspaceConfig } from "./workspace-config";

test("WorkspaceConfig.default() must match the Zod shape", () => {
  // Passing the hardcoded default to zod in runtime is ugly
  const result = validateSchema(WorkspaceConfigSchema)(
    WorkspaceConfig.default(),
  );
  expect(result.isOk()).toBe(true);
});
