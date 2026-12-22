use std::path::{Path, PathBuf};
use std::process::Command;

pub struct Inspector { lib: String }
      impl Inspector
    { // --------------------------------------------------------------------------------------
        pub fn new(lib: &str) -> Self { Self { lib: lib.to_string() } }

        /// Run the inspection pipeline on the library.
        pub fn inspect_lib(&self)
        { // -----------------------------------------------------------------
            let Some(crate_path) = self.resolve_path() else
            { eprintln!("Could not locate `{}` in Cargo registry.", self.lib); return; };

            let src_dir = crate_path.join("src");
            self.map_library(&src_dir); self.dump_api(&src_dir);
        } // -----------------------------------------------------------------

        /// Resolve the crate's directory inside the local Cargo registry.
        fn resolve_path(&self) -> Option<PathBuf>
        { // -----------------------------------------------------------------
            let cargo_home = std::env::var_os("CARGO_HOME").map(PathBuf::from)
                .or_else(|| std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))
                .map(|h| PathBuf::from(h).join(".cargo")))?;

            let prefix = format!("{}-", self.lib);
            let registry_src = cargo_home.join("registry/src");

            std::fs::read_dir(registry_src).ok()?
                .flatten().map(|e| e.path()).filter(|p| p.is_dir())
                .filter_map(|idx| std::fs::read_dir(idx).ok())
                .flatten().flatten().map(|e| e.path())
                .filter(|p| p.file_name().and_then(|n| n.to_str())
                    .and_then(|n| n.strip_prefix(&prefix))
                    .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit())))
                .max()
        } // -----------------------------------------------------------------

        /// Map the file layout of the crate (requires `ripgrep`).
        fn map_library(&self, src_dir: &Path)
        { Command::new("rg").arg("--files").arg(src_dir).status().unwrap(); }

        /// Dump the public API of the crate to `stdout`.
        fn dump_api(&self, src_dir: &Path)
        { Command::new("rg").args(["-n", r"^pub (struct|enum|trait|fn|type)\b"]).arg(src_dir).status().unwrap(); }
    } // --------------------------------------------------------------------------------------
