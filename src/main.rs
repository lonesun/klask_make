use clap::{Parser, ValueEnum, ValueHint};
use klask::Settings;

use std::path::PathBuf;

use diagnostic_tool::inspector::Inspector;
// Placeholder app name and description. -------------------------
static APP_NAME : &str = "Placeholder App Name";
static APP_ABOUT: &str = "Inspect local files and code libraries.";
// ---------------------------------------------------------------

#[derive(Debug, Parser)]
#[clap(name = APP_NAME, about = APP_ABOUT)]
// ------------------------------------------------------------------------------------
                                struct Args
{ // ----------------------------------------------------------------------------------
    #[clap(short, long, value_hint = ValueHint::FilePath)] file: Option<PathBuf>,
    #[clap(short, long, value_hint = ValueHint::DirPath)] directory: Option<PathBuf>,
    #[clap(short, long, value_hint = ValueHint::Other)] library: Option<String>,
    #[clap(short, long, value_enum, default_value_t = Mode::OptionA)] mode: Mode,
    #[clap(short, long, value_hint = ValueHint::Other)] search: Option<String>,
} // ----------------------------------------------------------------------------------

#[derive(Debug, Clone, ValueEnum)]
enum Mode { OptionA, OptionB }

fn main()
{   // ---------------------------------------------------------------------------------
    diagnostic_tool::initialize_winit_backend();
    klask::run_derived::<Args, _>
    (Settings { custom_font: Some(diagnostic_tool::setup::FONT), ..Default::default() },
    // ---------------------------------------------------------------------------------
        |args|
        {
            //
            // let file_path -> deprecated assignment step...
            /* let library = args.library.as_deref() */ { Inspector::new(library).inspect_lib(); }

            if let Some(file_path) = &args.file // (...since `if let Some(file_path)` assigns it dynamically)
            {   let filename = diagnostic_tool::derive_filename(file_path); let root_dir = diagnostic_tool::derive_dir_root(file_path); let file_dir = diagnostic_tool::derive_file_dir(file_path);
                if args.directory.is_some() /* only print if directory argument is set */ { println!("Root: {:?}\nDirectory: {:?}\n", root_dir, file_dir); }
                println!("Selected file: {}", filename); if let (Ok(content), Some(sought_str)) = (std::fs::read_to_string(file_path), args.search.as_deref()) { println!("File content length: {}\nNo. of strings matching pattern `{sought_str}` in `{filename}`: {}", content.len(), content.split(sought_str).count() - 1); } }

            println!("Selected mode: {:?}", args.mode);
        }
    );
}
