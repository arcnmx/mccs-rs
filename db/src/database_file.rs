#![cfg_attr(not(feature = "serde"), allow(dead_code))]

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use {super::*, mccs::FeatureCode};

#[derive(Debug, Clone)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(rename_all = "snake_case", deny_unknown_fields)
)]
pub(crate) struct DatabaseGroup {
    pub(crate) id: String,
    pub(crate) name: String,
}

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
pub(crate) enum DatabaseType {
    Table,
    #[cfg_attr(feature = "serde", serde(rename = "nc"))]
    NonContinuous,
    #[cfg_attr(feature = "serde", serde(rename = "c"))]
    Continuous,
}

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub(crate) enum DatabaseReadWrite {
    #[cfg_attr(feature = "serde", serde(rename = "r"))]
    ReadOnly,
    #[cfg_attr(feature = "serde", serde(rename = "w"))]
    WriteOnly,
    #[cfg_attr(feature = "serde", serde(rename = "rw"))]
    ReadWrite,
}

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(untagged))]
pub(crate) enum DatabaseValue {
    Value(u8),
    Range(version_req::Req<FeatureCode>),
}

#[derive(Debug, Clone)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(rename_all = "snake_case", deny_unknown_fields)
)]
pub(crate) struct DatabaseValueDesc {
    pub(crate) value: DatabaseValue,
    pub(crate) name: String,
    #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
    pub(crate) desc: Option<String>,
    #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
    pub(crate) desc_long: Option<String>,
}
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(Deserialize), serde(rename_all = "lowercase"))]
pub(crate) enum DatabaseInterpretationId {
    CodePage,
    NonZeroWrite,
    VcpVersion,
}

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(Deserialize), serde(untagged))]
pub(crate) enum DatabaseInterpretation {
    Id(DatabaseInterpretationId),
    Values(Vec<DatabaseValueDesc>),
}

#[derive(Debug, Clone)]
#[cfg_attr(
    feature = "serde",
    derive(Deserialize),
    serde(rename_all = "snake_case", deny_unknown_fields)
)]
pub(crate) struct DatabaseFeature {
    pub(crate) code: FeatureCode,
    #[cfg_attr(feature = "serde", serde(default))]
    pub(crate) version: version_req::VersionReq,
    pub(crate) name: Option<String>,
    #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
    pub(crate) desc: Option<String>,
    #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
    pub(crate) group: Option<String>,
    #[cfg_attr(feature = "serde", serde(rename = "type"))]
    pub(crate) ty: Option<DatabaseType>,
    #[cfg_attr(feature = "serde", serde(default))]
    pub(crate) interpretation: Option<DatabaseInterpretation>,
    #[cfg_attr(feature = "serde", serde(default))]
    pub(crate) mandatory: bool,
    pub(crate) access: Option<DatabaseReadWrite>,
    #[allow(dead_code)]
    #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
    pub(crate) desc_long: Option<String>,
    #[cfg_attr(feature = "serde", serde(default, rename = "interacts"))]
    pub(crate) interacts_with: Vec<FeatureCode>,
}

#[derive(Debug, Clone)]
#[cfg_attr(
    feature = "serde",
    derive(Deserialize),
    serde(rename_all = "snake_case", deny_unknown_fields)
)]
#[doc(hidden)]
pub struct DatabaseFile {
    pub(crate) groups: Vec<DatabaseGroup>,
    pub(crate) vcp_features: Vec<DatabaseFeature>,
}

#[cfg(feature = "serde")]
impl Default for DatabaseFile {
    fn default() -> Self {
        let data = include_bytes!("../data/mccs.yml");
        serde_yaml::from_slice(data).unwrap()
    }
}

#[cfg(not(feature = "serde"))]
include!("database_file_default.rs");
