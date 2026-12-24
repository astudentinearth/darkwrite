import data from "@emoji-mart/data";
import { init as initEmojiPicker } from "emoji-mart";
import App from "./App";
import {
  DarkwriteAPIClient,
  initializeWorkspaceManagerApi,
} from "./api/api-client";
import "./globals.css";
import "./i18n";
import { DarkwriteDefault, dwErr } from "@darkwrite/common";
import { ok, safeTry } from "neverthrow";
import { flushPendingEditorSaves } from "./features/editor/store/editor-middleware";
import {
  InitializationFailureScreen,
  RootErrorBoundary,
} from "./features/error/root-error-boundary";
import { WorkspaceManagerRoot } from "./features/workspace-manager/root";
import {
  checkForUpdatesOnStartup,
  correctWorkspaceState,
  initializeUserPrefs,
  loadInitialClientInfo,
  loadInitialFileLinks,
  loadInitialNotes,
} from "./init";
import { initalizePlatform } from "./lib/platform";
import { applyTheme } from "./lib/theme-util";
import { ReactRootContainer } from "./react-root-helper";
import store from "./store";

const renderApp = () =>
  correctWorkspaceState(store)
    .andThen(loadInitialFileLinks)
    .andThen(loadInitialNotes)
    .andThen(loadInitialClientInfo)
    .andThen(checkForUpdatesOnStartup)
    .andTee(() =>
      ReactRootContainer.root.render(
        <RootErrorBoundary>
          <App store={store} />
        </RootErrorBoundary>,
      ),
    );

const init = () =>
  safeTry(async function* () {
    await window.initPreload();
    DarkwriteAPIClient.initialize();
    initializeWorkspaceManagerApi();

    if (window.api) {
      // we are in a workbench
      window.addEventListener("beforeunload", flushPendingEditorSaves);
      initEmojiPicker({ data });
      yield* initializeUserPrefs(store).andThen(initalizePlatform);
      alert("Hello world from a workspace!");
      return ok();
    } else if (window.workspaceManagerApi) {
      // we are in the workspace manager
      applyTheme(DarkwriteDefault);
      ReactRootContainer.root.render(<WorkspaceManagerRoot />);
      return ok();
    } else
      dwErr(
        "Neither window.api nor window.workspaceManagerApi is defined. This should never happen.",
      );

    return ok();
  }).orTee((err) =>
    ReactRootContainer.root.render(<InitializationFailureScreen error={err} />),
  );

init();
