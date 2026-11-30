use std::fmt::Display;

use napi_derive::napi;
use serde::{Deserialize, Serialize};

use crate::workspace::WorkspaceError;

#[derive(Deserialize, Debug, Clone, Serialize)]
#[napi(object)]
pub struct WorkspaceInfo {
    pub name: String,
    pub version: i32,
}

impl WorkspaceInfo {
    pub fn from_str(data: &str) -> Result<WorkspaceInfo, WorkspaceError> {
        toml::from_str::<WorkspaceInfo>(data)
            .map_err(|e| WorkspaceError::InvalidManifest(e.message().into()))
    }

    pub fn to_string(&self) -> Result<String, WorkspaceError> {
        Ok(toml::to_string(self)?)
    }

    pub fn default() -> WorkspaceInfo {
        WorkspaceInfo {
            name: String::from("My workspace"),
            version: 1,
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

        let result1 = WorkspaceInfo::from_str(case1).unwrap();

        assert_eq!(result1.name, String::from("My workspace"));
        assert_eq!(result1.version, 1);

        let result2 = WorkspaceInfo::from_str(case2);
        assert!(result2.is_err());
        println!("Error: {}", result2.unwrap_err());
    }
}
