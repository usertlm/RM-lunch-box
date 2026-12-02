//! Port a Java modpack to RustMinecraft (`docs/modpacks.md`): the steps behind the
//! `rust_minecraft-port-pack` command, and the launcher's "Import modpack".
//!
//! Every step reads and writes files in a work folder (`pipeline`), so it can
//! be rerun, resumed and inspected. The work folder belongs to the user: the
//! jars they downloaded and what is carried over from them stay there and
//! are never uploaded or committed.
pub mod carry;
pub mod check;
pub mod classes;
pub mod classify;
pub mod code;
pub mod fetch;
#[cfg(test)]
mod golden;
pub mod import;
pub mod inventory;
pub mod jar;
pub mod modrinth;
pub mod oracle;
pub mod pipeline;
pub mod processors;
pub mod report;
pub mod rules;
pub mod worldgen;
