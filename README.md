# Aleph - Universal TBC Library

> Made by **Lautaro Bonseñor**

A Rust Library that centers on an Universal Turn Based Combat System, which means that it is meant for the development for any TBC backend.

The name of this concept is the Spell-Event-Effect System (or SEES for short, in honor of Persona 3) 

### Spell
A ***spell*** is an action or set of instructions chosen by a player
> **Example:** A spell in which I drain a companion's health to 1, and with the health that I took I attack an enemy
>
> This is easily doable with functions like 
> 
> ```rs
> let hp = get_current_hp(companion);
> deal_damage(companion, hp - 1);
> deal_damage(enemy, hp - 1);
> ```

### Event 
An ***event*** is something that happens in the battle, it is up to the programmer's creativity to set up as many events as they want.
> **Examples:** `OnTurnStart`, `OnDealDamage`, `OnHeal`, `OnDeath`, `OnKill`, `OnParry`, etc

### Effect
An ***effect*** is an action or set of instructions triggered by an **event**.
> **Example**: An enemy deals damage, the effect `Counter` is triggered by `OnDamageRecieved`, the effect deals damage to the enemy

In order to avoid infinite loops, events can only be triggered once per type per combatant in an action phase.

Let's use a step-by-step example:

```md
--- List of allies: A
--- List of enemies: B, C 
+++ A and B have Counter 
+++ A has Salvage, which heals them a bit after receiving damage 

# B's turn:
- B deals damage to A
- A's Counter is triggered by `OnDamageReceived`, deals damage to B
- A's Salvage is triggered by `OnDamageReceived`, heals a bit
- For A: `OnDamageReceived` gets blocked until next turn
- B's Counter is triggered by `OnDamageReceived`, deals damage to A
- For B: `OnDamageReceived` gets blocked until next turn
- Since `OnDamageReceived` is blocked for A, Counter isn't triggered

# C's turn:
- C deals damage to A
- A's Counter is triggered by `OnDamageReceived`, deals damage to C
- A's Salvage is triggered by `OnDamageReceived`, heals a bit
- For A: `OnDamageReceived` gets blocked until next turn
```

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