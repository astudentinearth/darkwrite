export function showAppMenu() {
  // NOTE: We won't show the app menu button on non-workbench windows.
  // This can stay as an optional chain.
  window.api?.showAppMenu();
}
