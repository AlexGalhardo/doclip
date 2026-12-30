//! End-to-end QA robot for the DoClip desktop app. Windows only.

#![cfg(windows)]

pub mod driver;
pub mod gui;
pub mod inspect;
pub mod issues;
pub mod mcp;
pub mod media_probe;
pub mod report;
pub mod runner;
pub mod sandbox;
pub mod scenarios;
pub mod screenshots;
pub mod totp;
pub mod win32;
