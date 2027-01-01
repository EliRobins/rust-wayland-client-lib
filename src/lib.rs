#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::cast_sign_loss)]
#![allow(clippy::cast_possible_wrap)]

mod c_wrapper;

pub mod color;
pub mod pixels;
pub mod config_types;
pub mod client_state;

pub use color::Color;
pub use pixels::Pixels;
pub use config_types::{layer_surface, SurfaceConfig, RoleConfig, InputRegion};
pub use client_state::ClientState;
