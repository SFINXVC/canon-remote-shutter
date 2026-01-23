#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]

pub(crate) mod internals {
    include!(concat!(env!("OUT_DIR"), "/edsdk_bindings.rs"));
}

pub(crate) mod camera;
pub(crate) mod directory;
pub(crate) mod eds;
pub(crate) mod events;
pub(crate) mod stream;
pub(crate) mod types;

pub use camera::*;
pub use directory::*;
pub use eds::*;
pub use events::*;
pub use stream::*;
pub use types::*;
