# Aleph - Universal TBC Library

> Made by **Lautaro Bonseñor**

A Rust Library that centers on an Universal Turn Based Combat System, which means that it is meant for the development for any TBC backend.

## Game-Specific Changes

### Damage Types

In `model/src/damage.rs`, change the DamageTypes according to the game

```rs
/// Number of damage/spell types in the system
pub const DAMAGE_TYPE_COUNT: usize = 13;

/// Different types of damage that can be dealt
#[derive(Copy, Debug, Clone, Serialize, Deserialize)]
#[repr(usize)]
pub enum DamageType {
    Slash = 0,
    Pierce,
    Blunt,
    Thaumaturgy,
    Theurgy,
    Goetia,
    Support,
    Poison,
    Bleed,
    Burn,
    Frost,
    Zahir,
    Sleep,
}
```