// حسابات - Calculations module
// Each calculation type has its own submodule

pub mod brick_calculations;
pub mod mortar_calculations;
pub mod wall_materials_calculations;
pub mod slab_calculations;
pub mod slab_chairs_calculations;
pub mod formwork_calculations;
pub mod beam_calculations;
pub mod stairs_calculations;

pub use brick_calculations::BrickCalculations;
pub use mortar_calculations::MortarCalculations;
pub use wall_materials_calculations::WallMaterialsCalculations;
pub use slab_calculations::SlabCalculations;
pub use slab_chairs_calculations::SlabChairsCalculations;
pub use formwork_calculations::FormworkCalculations;
pub use beam_calculations::BeamCalculations;
pub use stairs_calculations::StairsCalculations;
