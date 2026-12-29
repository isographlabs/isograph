use std::net::{Ipv4Addr, TcpStream};

use prelude::Postfix;

use crate::discover::{self, ConfigPath, PortFile};
use crate::{ConfigFlag, executable_name};

/// The identifier that the linker wrote into an executable, in hexadecimal.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct BuildId(String);

impl BuildId {
    /// Reads the id from memory, so a build that replaces the file on disk
    /// does not change the answer. `None` if the linker wrote no id.
    pub(crate) fn of_this_process() -> Option<Self> {
        buildid::build_id().map(|bytes| {
            Self(
                bytes
                    .iter()
                    .flat_map(|byte| [byte >> 4, byte & 0xf])
                    .map(|digit| {
                        char::from_digit(digit.to(), 16).expect("half a byte is less than 16")
                    })
                    .collect::<String>(),
            )
        })
    }
}

#[derive(Debug, thiserror::Error)]
#[error(
    "the running daemon is a different build of isograph\n  \
     daemon:  {}\n  \
     command: {}\n\
     Run `{} restart --config {}`.",
    .daemon.as_ref().map_or("no build id", |id| id.0.as_str()),
    .command.as_ref().map_or("no build id", |id| id.0.as_str()),
    executable_name(),
    .config.path().as_path().display()
)]
pub(crate) struct DifferentBuild {
    config: ConfigPath,
    daemon: Option<BuildId>,
    command: Option<BuildId>,
}

/// Fails if the running daemon of this config is a different build.
pub(crate) fn check(id: &ConfigFlag) -> Result<(), DifferentBuild> {
    // The command itself reports a missing config and an invalid port file.
    let Ok((config, instance)) = discover::instance_for_config_path(id.config.as_deref()) else {
        return ().wrap_ok();
    };
    let Ok(PortFile {
        port,
        build: daemon,
        ..
    }) = discover::read_port(discover::port_file(instance.lock_file()).reference())
    else {
        return ().wrap_ok();
    };
    let command = BuildId::of_this_process();
    // A daemon that was killed leaves its port file, and nothing listens.
    if daemon == command || TcpStream::connect((Ipv4Addr::LOCALHOST, port.get())).is_err() {
        return ().wrap_ok();
    }
    DifferentBuild {
        config,
        daemon,
        command,
    }
    .wrap_err()
}
