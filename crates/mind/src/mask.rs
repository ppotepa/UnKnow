//! Module ablation masks.

use crate::topo::Module;

/// Which modules are switched off (held at zero, contributing nothing) and which are frozen
/// (learning never changes a parameter that reads from them).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Mask {
    off: u16,
    frozen: u16,
}

impl Mask {
    /// No module is off or frozen.
    pub fn none() -> Mask {
        Mask::default()
    }

    /// Switches a module off.
    pub fn off(mut self, m: Module) -> Mask {
        self.off |= 1 << (m as u8);
        self
    }

    /// Freezes the parameters that read from a module.
    pub fn freeze(mut self, m: Module) -> Mask {
        self.frozen |= 1 << (m as u8);
        self
    }

    /// True when the module is switched off.
    pub fn is_off(&self, m: Module) -> bool {
        self.off & (1 << (m as u8)) != 0
    }

    /// True when the module is frozen.
    pub fn is_frozen(&self, m: Module) -> bool {
        self.frozen & (1 << (m as u8)) != 0
    }
}
