use napi_derive::napi;
use serde::{Deserialize, Serialize};

use crate::workspace::WorkspaceError;

#[derive(Deserialize, Debug, Clone, Serialize)]
#[napi(object)]
pub struct WorkspaceInfo {
    /// FIXME: use directory name instead
    pub name: String,
    pub version: i32,
}

impl WorkspaceInfo {
    pub fn from_toml(data: &str) -> Result<WorkspaceInfo, WorkspaceError> {
        toml::from_str::<WorkspaceInfo>(data)
            .map_err(|e| WorkspaceError::InvalidManifest(e.message().into()))
    }

    pub fn to_toml(&self) -> Result<String, WorkspaceError> {
        Ok(toml::to_string(self)?)
    }

    pub fn default() -> WorkspaceInfo {
        WorkspaceInfo {
            name: String::from("My workspace"),
            version: WorkspaceInfo::current_version(),
        }
    }

    pub fn current_version() -> i32 {
        crate::config::CURRENT_WORKSPACE_REVISION
    }

    pub fn with_name(name: &str) -> WorkspaceInfo {
        WorkspaceInfo {
            name: name.into(),
            version: WorkspaceInfo::current_version(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_str() {
        let case1 = "name = \"My workspace\"
      version = 1";

        let case2 = "name = 24
      version = \"bogus\"";

        let result1 = WorkspaceInfo::from_toml(case1).unwrap();

        assert_eq!(result1.name, String::from("My workspace"));
        assert_eq!(result1.version, 1);

        let result2 = WorkspaceInfo::from_toml(case2);
        assert!(result2.is_err());
        println!("Error: {}", result2.unwrap_err());
    }
}
