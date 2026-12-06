//! Brushworks — a Paint.NET-style layered image editor for macOS.
//!
//! The crate is split so that every part except the egui front end is testable
//! without a window: document model, painting kernels, and file formats.

pub mod app;
pub mod blend;
pub mod document;
pub mod formats;
pub mod history;
pub mod keymap;
pub mod native_menu;
pub mod ops;
pub mod paint;
pub mod selection;
pub mod theme;
pub mod tools;
pub mod ui;
pub mod version;
