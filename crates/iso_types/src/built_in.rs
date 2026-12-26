use std::sync::LazyLock;

use intern::string_key::Intern;
use prelude::Postfix;

use crate::EntityName;

pub static ARRAY: LazyLock<EntityName> = LazyLock::new(|| "Array".intern().to());
pub static ROOT: LazyLock<EntityName> = LazyLock::new(|| "Root".intern().to());

pub static UNIT: LazyLock<EntityName> = LazyLock::new(|| "Unit".intern().to());

pub const STRING: &str = "String";
pub const NUMBER: &str = "Number";
pub const BOOLEAN: &str = "Boolean";
