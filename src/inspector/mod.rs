use std::path::{Path, PathBuf};
use std::process::Command;

pub mod environment;
pub mod resolve_path;

pub struct Inspector { lib: String }
      impl Inspector
    {   // ---------------------------------------------------------------------
        pub fn new(lib: &str) -> Self // create a new Inspector (needs library name)
        { Self { lib: lib.to_string() } }
        // ---------------------------------------------------------------------

        pub fn check_env(env: &str)
        { // -------------------------------------------------------------------
            let actual_path = std::env::var_os(env);
            if let Some(val) = std::env::var_os(env)
            { println!("`{}` is set to `{:?}`", env, val); }
            else { eprintln!("`{}` environment variable is not set\n- looked in {:?}", env, actual_path); }
        } // -------------------------------------------------------------------

        pub fn inspect_lib(&self)
        { // -----------------------------------------------------------------
            let Some(crate_path) = self.resolve_path() else
            { eprintln!("Could not locate `{}` in Cargo registry.\nLooked in {:?}", self.lib, resolve_path::path_to_registry()); return; };


            self.map_library(&crate_path); self.dump_api(&crate_path);
        } // -----------------------------------------------------------------

        /// Resolve the crate's directory inside the local Cargo registry.
        fn resolve_path(&self) -> Option<PathBuf>
        { // -----------------------------------------------------------------
            let cargo_home = resolve_path::path_to_registry();
            let cargo_registry_path = cargo_home.join("registry/src");
            resolve_path::fetch_registry_source(&cargo_registry_path, &self.lib)
        } // -----------------------------------------------------------------

        /// Map the file layout of the crate (requires `ripgrep`).
        fn map_library(&self, crate_path: &Path)
        { Command::new("rg").current_dir(crate_path).args(["--files", "src"]).status().unwrap(); }

        /// Dump the public API of the crate to `stdout`.
        fn dump_api(&self, crate_path: &Path)
        { Command::new("rg").current_dir(crate_path).args(["-n", r"^pub (struct|enum|trait|fn|type)\b", "src"]).status().unwrap(); }
    } // --------------------------------------------------------------------------------------
