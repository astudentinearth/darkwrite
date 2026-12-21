import { randomUUID } from "node:crypto";
import { readFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { DwErrorCode } from "@darkwrite/common";
import { chmod, mkdir } from "fs-extra";
import { createFixture } from "fs-fixture";
import Config from "@/config";
import { assertExists } from "@/lib/fs";
import { stringifyToml } from "@/lib/toml";
import { openWorkspace } from "./workspace";
import { WorkspaceConfig } from "./workspace-config";
import { WorkspaceFs } from "./workspace-fs";

const tmp = () => join(tmpdir(), `darkwrite-test-${randomUUID()}/`);

describe(openWorkspace.name, () => {
  it("should initialize a new workspace", async () => {
    const path = tmp();
    const fs = WorkspaceFs(path);
    const result = await openWorkspace(path);

    expect(result.isOk()).toBe(true);
    expect((await assertExists(path)).isOk()).toBe(true);
    expect((await assertExists(fs.manifestPath)).isOk()).toBe(true);
    expect((await assertExists(fs.dataDir)).isOk()).toBe(true);
    expect(
      await readFile(join(path, Config.Workspace.ManifestPath), "utf8"),
    ).toBe(stringifyToml(WorkspaceConfig.default()));
  });

  it("should open a workspace while leaving manifest intact", async () => {
    const config = WorkspaceConfig.default();
    config.attachments_directory = "foo/";
    const configToml = stringifyToml(config);

    const fixture = await createFixture({
      [Config.Workspace.ManifestPath]: configToml,
    });

    const result = (await openWorkspace(fixture.path))._unsafeUnwrap();
    expect(result.getConfig()).toEqual(config);

    // is the manifest still there?
    const manifest = await readFile(
      join(fixture.path, Config.Workspace.ManifestPath),
      "utf8",
    );

    expect(manifest).toBe(configToml);
    await fixture.rm();
  });

  it("should err on an invalid manifest", async () => {
    const configToml = "[[invalid toml foo bar";
    const fixture = await createFixture({
      [Config.Workspace.ManifestPath]: configToml,
    });

    const result = await openWorkspace(fixture.path);
    expect(result.isErr()).toBe(true);
    expect(result._unsafeUnwrapErr().code).toBe(DwErrorCode.InvalidManifest);

    // is the manifest still there?
    const manifest = await readFile(
      join(fixture.path, Config.Workspace.ManifestPath),
      "utf8",
    );

    expect(manifest).toBe(configToml);
    await fixture.rm();
  });

  it("should propagate IO errors", async () => {
    const fixture = await createFixture({ workspace: "some file" });

    const result = await openWorkspace(join(fixture.path, "workspace"));

    expect(result._unsafeUnwrapErr().code).toBe(DwErrorCode.IoError);
    await fixture.rm();
  });

  it("should refuse to downgrade", async () => {
    const fixture = await createFixture({
      [Config.Workspace.ManifestPath]: stringifyToml({
        ...WorkspaceConfig.default(),
        version: Config.Workspace.CurrentRevision + 1, // always a downgrade
      }),
    });

    const result = await openWorkspace(fixture.path);
    expect(result.isErr()).toBe(true);
    expect(result._unsafeUnwrapErr().code).toBe(DwErrorCode.WorkspaceDowngrade);
    await fixture.rm();
  });
});
