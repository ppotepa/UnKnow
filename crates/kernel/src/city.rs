//! The city a thing belongs to. The world has one city today; ids are never reused.

/// A city of the world.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct CityId(pub u16);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn city_default_is_zero() {
        assert_eq!(CityId::default(), CityId(0));
    }
}
