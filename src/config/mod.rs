//! Configuration, theming, and system utilities for Gophie.

mod bookmarks;
mod config_file;
mod config_manager;
mod system_fonts;
mod system_util;
mod theme;

pub use bookmarks::{Bookmark, BookmarkStore};
pub use config_file::ConfigFile;
pub use config_manager::{AppSettings, ConfigManager};
pub use system_fonts::SystemFonts;
pub use system_util::SystemUtility;
pub use theme::{color_to_hex, parse_hex_color, NavigationBarPosition, Theme, WindowAppearance};
