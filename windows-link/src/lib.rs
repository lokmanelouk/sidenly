//! Stands in for Microsoft's windows-link: it links with the ready-made import libraries of windows-targets,
//! so the panel builds with plain Rust and needs no extra tools (dlltool and an assembler).
#![no_std]
pub use windows_targets::link;
