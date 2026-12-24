use std::{fs, io};

use isograph_config::IsographProjectConfig;
use prelude::Postfix;
use schemars::schema_for;

fn main() -> io::Result<()> {
    let schema = schema_for!(IsographProjectConfig);
    let text = serde_json::to_string_pretty(schema.reference())?;
    fs::write(
        "./libs/isograph-compiler/isograph-config-schema.json",
        format!("{text}\n"),
    )
}
