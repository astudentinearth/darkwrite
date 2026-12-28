import { randomUUID } from "node:crypto";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { validateSchema } from "@darkwrite/common";
import { pathExists, readFile } from "fs-extra";
import { createFixture } from "fs-fixture";
import { expect, it } from "vitest";
import { rmIfExists } from "@/lib/fs";
import { parseToml, stringifyToml } from "@/lib/toml";
import {
  defaultWorkspacesFile,
  type KnownWorkspaceEntry,
  RecentWorkspacesFileSchema,
  WorkspaceManager,
} from "./workspace-manager";

const tmpFile = () => join(tmpdir(), `workspaces-${randomUUID()}.toml`);

const getTestManager = async () => {
  const onChanged = vi.fn((_: KnownWorkspaceEntry[]) => {});
  const fixture = await createFixture({
    workspace: {},
    "workspaces.toml": "",
    "workspaces.toml.bak": "",
  });

  const manager = WorkspaceManager({
    workspacesFilePath: fixture.getPath("workspaces.toml"),
    workspacesFileBackupPath: fixture.getPath("workspaces.toml.bak"),
    onWorkspacesChanged: onChanged,
  });

  return { manager, onChanged, fixture, dispose: () => fixture.rm() };
};

it("defaultFile matches the workspace schema", () => {
  const result = RecentWorkspacesFileSchema.safeParse(defaultWorkspacesFile());
  expect(result.success).toBe(true);
});

describe("WorkspaceManager::init", () => {
  it("initializes when the file does not exist", async () => {
    const workspacesFilePath = tmpFile(),
      workspacesFileBackupPath = tmpFile();
    const { init } = WorkspaceManager({
      workspacesFilePath,
      workspacesFileBackupPath,
    });

    const result = await init();
    expect(result.isOk()).toBe(true);
    expect(await pathExists(workspacesFileBackupPath)).toBe(false);

    const text = await readFile(workspacesFilePath, "utf-8");
    const parsed = parseToml(text)
      .andThen(validateSchema(RecentWorkspacesFileSchema))
      ._unsafeUnwrap();
    expect(parsed.version).toBe(defaultWorkspacesFile().version);
    expect(parsed.workspaces).toStrictEqual(defaultWorkspacesFile().workspaces);

    await rmIfExists(workspacesFilePath);
    await rmIfExists(workspacesFileBackupPath);
  });

  it("loads from the file", async () => {
    const original: RecentWorkspacesFileSchema = {
      ...defaultWorkspacesFile(),
      workspaces: [{ path: "/home/burak/test-workspace" }],
    };

    const fixture = await createFixture({
      "workspaces.toml": stringifyToml(original),
    });

    const manager = WorkspaceManager({
      workspacesFilePath: fixture.getPath("workspaces.toml"),
      workspacesFileBackupPath: `${fixture.getPath("workspaces.toml")}.bak`,
    });

    const result = await manager.init();
    expect(result.isOk()).toBe(true);

    expect(manager.getWorkspaces()).toStrictEqual(original.workspaces);
    await fixture.rm();
  });

  it("handles backup behavior correctly", async () => {
    const broken = "[[ invalid toml";
    const fixture = await createFixture({
      "workspaces.toml": broken,
    });
    const backupPath = `${fixture.getPath("workspaces.toml")}.bak`;
    const manager = WorkspaceManager({
      workspacesFilePath: fixture.getPath("workspaces.toml"),
      workspacesFileBackupPath: backupPath,
    });

    const result = await manager.init();
    expect(result.isOk()).toBe(true);

    const backupText = await readFile(backupPath, "utf8");
    expect(backupText).toBe(broken);
  });
});

describe("WorkspaceManager::addWorkspace", () => {
  it("adds", async () => {
    const spy = vi.fn((_: KnownWorkspaceEntry[]) => {});
    const fixture = await createFixture({
      workspace: {},
      "workspaces.toml": "",
      "workspaces.toml.bak": "",
    });

    const { init, addWorkspace } = WorkspaceManager({
      workspacesFilePath: fixture.getPath("workspaces.toml"),
      workspacesFileBackupPath: fixture.getPath("workspaces.toml.bak"),
      onWorkspacesChanged: spy,
    });

    const workspace = {
      path: fixture.getPath("workspace"),
    } satisfies KnownWorkspaceEntry;

    (await init())._unsafeUnwrap();
    const result = await addWorkspace(workspace.path);
    expect(result.isOk()).toBe(true);
    expect(spy).toHaveBeenCalledExactlyOnceWith([workspace]);
  });

  it("keeps the list deduplicated", async () => {
    const spy = vi.fn((_: KnownWorkspaceEntry[]) => {});
    const fixture = await createFixture({
      workspace: {},
      "workspaces.toml": "",
      "workspaces.toml.bak": "",
    });

    const { init, addWorkspace } = WorkspaceManager({
      workspacesFilePath: fixture.getPath("workspaces.toml"),
      workspacesFileBackupPath: fixture.getPath("workspaces.toml.bak"),
      onWorkspacesChanged: spy,
    });

    const workspace = {
      path: fixture.getPath("workspace"),
    } satisfies KnownWorkspaceEntry;

    (await init())._unsafeUnwrap();
    const result1 = await addWorkspace(workspace.path);
    const result2 = await addWorkspace(workspace.path);
    expect(result1.isOk()).toBe(true);
    expect(result2.isOk()).toBe(true);
    expect(spy).toHaveBeenLastCalledWith([workspace]);
  });
});

describe("WorkspaceManager::removeWorkspace", () => {
  it("removes a workspace", async () => {
    const { manager, onChanged, dispose } = await getTestManager();
    (await manager.init())._unsafeUnwrap();
    (await manager.addWorkspace("/foo/"))._unsafeUnwrap();
    (await manager.addWorkspace("/bar/"))._unsafeUnwrap();

    const result = await manager.removeWorkspace("/foo/");

    expect(result.isOk()).toBe(true);
    expect(manager.getWorkspaces()).toStrictEqual([
      { path: "/bar/" } satisfies KnownWorkspaceEntry,
    ]);
    expect(onChanged).toHaveBeenLastCalledWith([{ path: "/bar/" }]);
    dispose();
  });

  it("returns ok if the workspace is not in the list", async () => {
    const { manager, onChanged, dispose } = await getTestManager();
    (await manager.init())._unsafeUnwrap();
    (await manager.addWorkspace("/bar/"))._unsafeUnwrap();

    const result = await manager.removeWorkspace("/foo/");

    expect(result.isOk()).toBe(true);
    expect(manager.getWorkspaces()).toStrictEqual([
      { path: "/bar/" } satisfies KnownWorkspaceEntry,
    ]);
    expect(onChanged).toHaveBeenLastCalledWith([{ path: "/bar/" }]);
    dispose();
  });
});
