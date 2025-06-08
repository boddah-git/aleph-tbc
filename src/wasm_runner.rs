use std::{cell::RefCell, collections::HashMap, fs, path::Path, rc::Rc};

use anyhow::{Context, Error, Ok};
use wasmtime::{Caller, Engine, Instance, Linker, Module, Store, TypedFunc};

use crate::spell::{EffectID, SpellID};

pub struct WasmRunner {
    engine: Engine,
    linker: Linker<Rc<RefCell<crate::api::HostApi>>>,
    spell_modules: HashMap<SpellID, Module>,
    effect_modules: HashMap<EffectID, Module>,
}

impl WasmRunner {
    /// Initialize the WASM runner, loading modules from a given directory.
    pub fn new(mods_dir: &Path) -> Result<Self, Error> {
        let engine = Engine::default();
        let mut linker = Linker::new(&engine);

        // TODO: add host functions into linker via HostApi
        linker.func_wrap(
            "env",
            "log",
            |mut caller: Caller<'_, Rc<RefCell<crate::api::HostApi>>>, ptr: i32, len: i32| {
                let memory = caller
                    .get_export("memory")
                    .and_then(|e| e.into_memory())
                    .ok_or_else(|| anyhow::anyhow!("Failed to find memory export"))?;

                let data = memory.data(&caller);
                let msg = std::str::from_utf8(&data[ptr as usize..(ptr + len) as usize])?;
                caller.data().borrow_mut().log(msg);
                Ok(())
            },
        )?;

        let mut runner = WasmRunner {
            engine,
            linker,
            spell_modules: HashMap::new(),
            effect_modules: HashMap::new(),
        };

        runner.load_mods(mods_dir)?;
        Ok(runner)
    }

    fn run_module(
        &mut self,
        module: &Module,
        module_id: &str,
        func_name: &str,
        json_data: &serde_json::Value,
        api: Rc<RefCell<crate::api::HostApi>>,
    ) -> Result<(), Error> {
        let mut store = Store::new(&self.engine, api.clone());
        self.linker.module(&mut store, module_id, module)?;
        let instance = self.linker.instantiate(&mut store, module)?;

        // Allocation
        let (ptr, len) = self.json_to_wasm(&mut store, &instance, json_data)?;

        let func: TypedFunc<(i32, i32), ()> = instance.get_typed_func(&mut store, func_name)?;

        func.call(&mut store, (ptr, len))?;

        Ok(())
    }

    pub fn run_spell(
        &mut self,
        spell_id: &SpellID,
        context: &serde_json::Value,
        api: Rc<RefCell<crate::api::HostApi>>,
    ) -> std::result::Result<(), Error> {
        let module = self
            .spell_modules
            .get(spell_id)
            .ok_or_else(|| anyhow::anyhow!("Spell module not found: {}", spell_id))?
            .clone();

        self.run_module(&module, spell_id, "cast", context, api)?;

        Ok(())
    }

    pub fn run_effect(
        &mut self,
        effect_id: &EffectID,
        context: &serde_json::Value,
        api: Rc<RefCell<crate::api::HostApi>>,
    ) -> std::result::Result<(), Error> {
        let module = self
            .effect_modules
            .get(effect_id)
            .ok_or_else(|| anyhow::anyhow!("Effect module not found: {}", effect_id))?
            .clone();

        self.run_module(&module, effect_id, "tick", context, api)?;

        Ok(())
    }

    /// Scans the mods directory and loads all spell/effect WASM modules.
    fn load_mods(&mut self, mods_dir: &Path) -> Result<(), Error> {
        for entry in fs::read_dir(mods_dir).context("Failed to read mods directory")? {
            let entry = entry?;
            let path = entry.path();

            if path.extension().and_then(|s| s.to_str()) == Some("wasm") {
                let bytes = fs::read(&path)
                    .with_context(|| format!("Failed to read WASM file: {:?}", path))?;
                let module = Module::from_binary(&self.engine, &bytes)
                    .with_context(|| format!("Failed to compile WASM module: {:?}", path))?;

                let name = path.file_stem().unwrap().to_string_lossy().to_string();
                if name.starts_with("spell_") {
                    self.spell_modules.insert(name.clone(), module);
                } else {
                    self.effect_modules.insert(name.clone(), module);
                }
            }
        }

        Ok(())
    }

    fn json_to_wasm(
        &self,
        store: &mut Store<Rc<RefCell<crate::api::HostApi>>>,
        instance: &Instance,
        json_data: &serde_json::Value,
    ) -> Result<(i32, i32), Error> {
        let data_bytes = serde_json::to_vec(json_data)?;
        let len = data_bytes.len() as i32;

        let alloc: TypedFunc<i32, i32> = instance.get_typed_func(&mut *store, "alloc")
            .context("Failed to get alloc function from WASM module")?;

        let ptr = alloc.call(&mut *store, len)?;

        let memory = instance
            .get_memory(&mut *store, "memory")
            .ok_or_else(|| anyhow::anyhow!("Failed to find memory export"))?;

        unsafe {
            let mem_data = memory.data_ptr(store).add(ptr as usize);
            std::ptr::copy_nonoverlapping(data_bytes.as_ptr(), mem_data, len as usize);
        }

        Ok((ptr, len))
    }
}
