/** The workspace format revision used by this version of Darkwrite. */
pub const CURRENT_WORKSPACE_REVISION: i32 = 1;

/** The subdirectory name to store Darkwrite data within workspace directories. */
pub const WORKSPACE_DATA_DIRECTORY: &'static str = ".darkwrite";

/** The name of the workspace manifest file within `WORKSPACE_DATA_DIRECTORY` */
pub const WORKSPACE_MANIFEST_FILENAME: &'static str = "workspace.toml";

/// The file extension order to check for a workspace wallpaper `(.darkwrite/wallpaper.{ext})`
pub const WORKSPACE_WALLPAPER_EXT_PRIORITY: [&'static str; 5] =
    ["png", "jpg", "jpeg", "webp", "gif"];

pub const WORKSPACE_ICON_EXT_PRIORITY: [&'static str; 5] = WORKSPACE_WALLPAPER_EXT_PRIORITY;

pub const WORKSPACE_DB_FILENAME: &'static str = "darkwrite.sqlite";
