use std::{cell::RefCell, path::Path, rc::Rc};

use anyhow::{Ok, Result};

use crate::{api::HostApi, combatant::Combatant, game_state::GameState, wasm_runner::WasmRunner};

pub struct App {
    runner: WasmRunner
}

pub struct Battle<> {
    pub state: Rc<RefCell<GameState>>,
    pub api: Rc<RefCell<HostApi>>,
    pub runner: WasmRunner,
}

impl App {
    pub fn new(mods_dir: &Path) -> Result<Self> {
        let runner = WasmRunner::new(mods_dir)?;
        Ok(Self { runner })
    }

    // pub fn start_battle(&self, allies: Vec<Combatant>, enemies: Vec<Combatant>) -> Battle {}
}