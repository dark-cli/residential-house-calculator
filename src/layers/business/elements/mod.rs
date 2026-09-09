#![allow(dead_code)]

pub mod wall;
pub mod slab;
pub mod beam;
pub mod stairs;

pub use wall::process_wall;
pub use slab::process_slab;
pub use beam::process_beam;
pub use stairs::process_stairs;
