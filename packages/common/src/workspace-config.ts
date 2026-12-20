import z from "zod";

export const WorkspaceConfigSchema = z.object({
  version: z.number(),
  attachments_directory: z.string().optional(),
});

export type WorkspaceConfig = z.infer<typeof WorkspaceConfigSchema>;
