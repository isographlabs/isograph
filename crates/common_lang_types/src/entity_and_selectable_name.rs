use serde::{Deserialize, Serialize};

use crate::{EntityName, SelectableName};

#[derive(Debug, PartialEq, Eq, Hash, Ord, PartialOrd, Clone, Copy, Serialize, Deserialize)]
pub struct EntityNameAndSelectableName {
    pub parent_entity_name: EntityName,
    pub selectable_name: SelectableName,
}
