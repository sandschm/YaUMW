//! The individual update sources.

mod catalog;
mod epic;
mod github;
mod gog;
mod registry;
mod steam;
mod store;
mod toolbox;
mod ubisoft;

pub use catalog::{ComponentSource, WingetSource};
pub use epic::{EpicLibrary, EpicSource, SignedInLibrary};
pub use github::GitHubSource;
pub use gog::{GogSource, GogState, installed_game};
pub use registry::installed_version;
pub use steam::SteamSource;
pub use store::{StoreSource, StoreUpdates, SystemStore};
pub use toolbox::ToolboxSource;
pub use ubisoft::UbisoftSource;
