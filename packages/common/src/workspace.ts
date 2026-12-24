import type { WorkspaceConfig } from "@/workspace-config";

export interface Workspace {
  id: string;
  name: string;
  iconUrl?: string | null;
  createdAt: string;
  config: WorkspaceConfig;
}

/** @deprecated use `Workspace` instead */
export type WorkspaceDTO = Workspace;

export interface WorkspaceResponseDTO {
  workspace: Workspace;
}

export interface WorkspacesResponseDTO {
  workspaces: Workspace[];
}

export interface WorkspaceV2 {
  /** Usually the basename of the directory. */
  name: string;

  /** Full path to the workspace directory. */
  path: string;
}
