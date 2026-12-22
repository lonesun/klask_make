use klask::Settings;
use crate::inspector::Inspector;

pub static FONT: &[u8] = include_bytes!("../maple-mono/desktop/MapleMono[wght].ttf");

/// Initialize **winit backend** for Linux.
/// 
/// Since winit uses old wayland, this forces X11 on Linux. It should be called early,
/// **before creating any windows**.
pub fn initialize_winit_backend() {
    #[cfg(target_os = "linux")]
    if std::env::var_os("WINIT_UNIX_BACKEND").is_none() {
        // SAFETY: Called at the start of main before any threads are spawned.
        unsafe { std::env::set_var("WINIT_UNIX_BACKEND", "x11") };
    }
}

use clap::{Parser, ValueHint};

use std::path::PathBuf;

// Placeholder app name and description. -------------------------
static APP_NAME : &str = "Placeholder App Name";
static APP_ABOUT: &str = "Inspect local files and code libraries.";
// ---------------------------------------------------------------

#[derive(Debug, Parser)]
#[clap(name = APP_NAME, about = APP_ABOUT)]
// ------------------------------------------------------------------------------------
                                    struct Args
{ // ----------------------------------------------------------------------------------

    // file system args
    #[clap(short, long, value_hint = ValueHint::FilePath)   ] file      : Option<PathBuf>,
    #[clap(short, long, value_hint = ValueHint::DirPath)    ] directory : Option<PathBuf>,
    #[clap(short, long, value_hint = ValueHint::Other)      ] environment : Option<String>,

    // reference and look-up args
    #[clap(short, long, value_hint = ValueHint::Other)      ] library   : Option<String>,
    #[clap(short, long, value_hint = ValueHint::Other)      ] search    : Option<String>,

} // ----------------------------------------------------------------------------------


pub fn app_main() {
    klask::run_derived::<Args, _>
    (Settings { custom_font: Some(FONT), ..Default::default() },
    // ---------------------------------------------------------------------------------
        |args|
        { // ---------------------------------------------------------------------------
            let library = args.library.as_deref();
            if let Some(library) = library { Inspector::new(library).inspect_lib(); }

            if let Some(env) = args.environment.as_deref() { Inspector::check_env(env); }

            if let Some(file_path) = &args.file
            { // ---------------------------------------------------------
                let filename = crate::derive_filename(file_path);
                let root_dir = crate::derive_dir_root(file_path);
                let file_dir = crate::derive_file_dir(file_path);

                if args.directory.is_some()
                { println!("Root: {:?}\nDirectory: {:?}\n", root_dir, file_dir); }
                
                if args.file.is_some()
                { println!("Selected file: {}", filename);}

                in_file_search(&file_path, &args.search.as_deref().unwrap_or(""));
            }
        }
    );
}

fn in_file_search(file: &PathBuf, sought: &str) {
    if let Ok(content) = std::fs::read_to_string(file)
    { println!( // ----------------------------------------------------------------------------------------------------
        "File content length: {}\n\
        No. of strings matching pattern `{sought}` in `{file:?}`: {}",
            content.len(), content.split(sought).count() - 1);
    } // --------------------------------------------------------------------------------------------------------------
}
