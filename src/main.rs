use clap::{Parser, ValueEnum, ValueHint};
use klask::Settings;

use std::path::PathBuf;
use std::path::{Component, /* Path */};


/// Placeholder app name and description. ------------------------
static APP_NAME : &str = "Placeholder App Name";
static APP_ABOUT: &str = "Describe your program's purpose here.";
// ---------------------------------------------------------------

/// Findables
static FOUND_STR: &str = "##";

#[derive(Debug, Parser)]
#[clap(name = APP_NAME, about = APP_ABOUT)]
// ------------------------------------------------------------------------------------
                                struct Args
{ // ----------------------------------------------------------------------------------
  // The `Args` struct holds CLI arguments. AS a struct, it defines the expected inputs,
  // so that `clap` can parse them automatically and `klask` can render them.
  // This showcases just how elegat `clap` really is; if the `ValueHint` is set on
  // `FilePath`, then the dialog box accepts a file selection and not a folder. The same
  // goes for `DirPath`: it expects a folder and will show a folder picker.
  // ----------------------------------------------------------------------------------
    #[clap(short, long, value_hint = ValueHint::FilePath)] file: PathBuf,
    #[clap(short, long, value_hint = ValueHint::DirPath)] directory: Option<PathBuf>,
    #[clap(short, long, value_enum, default_value_t = Mode::OptionA)] mode: Mode,
    #[clap(short, long, value_hint = ValueHint::Other)] search: String /* #[clap(short, long)] verbose: bool, */
} // ----------------------------------------------------------------------------------
  // IMPORTANT: If you get stuck when it comes to altering the GUI labels, bear in mind
  // that the labels come from the struct field names and NOT the `println!()` macros
  // below. In other words, the above `file`, `directory`, `mode` etc. become the labels;
  // the print labels don't affect the GUI but rather affect the console output.
  //                                                                          - Lonesun
  // P.S.
  // Also pay attention to the way that the elements glue together: the struct fields
  // define the options for the GUI, like e.g. `file` and `directory`, and then the code
  // uses them for logic, like `args.file` and `args.directory`.
  // ----------------------------------------------------------------------------------

#[derive(Debug, Clone, ValueEnum)]
enum Mode { OptionA, OptionB }

fn main()
{ // ----------------------------
    diagnostic_tool::initialize_winit_backend();
    klask::run_derived::<Args, _>       // <- <C, F>(settings: Settings, f: F) where C: IntoApp + FromArgMatches, F: FnOnce(C)
    (Settings::default(),                                   // todo: enable custom fonts: pub custom_font: Option<&'static [u8]>
    // --------------------------
        |args|
    // --------------------------
    // Explanation:
    // --------------------------------------------------------------------------------
    // Run the app loop here. It's a cascade, so whatever is passed in as an argument will
    // flow through the loop and surface whatever Ok or Some values occur. For example, if
    // a `file` is selected when you click "Run", then every `args.file.*` event will trigger.
    // If you have a file AND a directory selected when you click "Run", then both events will
    // trigger. The key insight is that each argument touches every part of the loop, but not
    // every event cares about every argument.
    // --------------------------------------------------------------------------------
        {
            // main data container
            let file_path = &args.file;

            // its sub-parts/-components
            let filename = file_path.file_name().unwrap_or_default().to_string_lossy();
            let root_dir = file_path.components().find_map(|component| match component { Component::Normal(name) => Some(name.to_string_lossy()), _ => None}).unwrap_or_default();
            let file_dir = file_path.parent().and_then(|parent| parent.file_name());

            let sought_str = &args.search;
            if args.directory.is_some() // only print if directory argument is set
            { println!("Root: {:?}\nDirectory: {:?}\n", root_dir, file_dir);}
            
            println!("Selected file: {}", filename);
            if let Ok(content) = std::fs::read_to_string(&args.file)
            // note: since the event here is a `read_to_string` accepting `args.file`
            // as its parameter, the result will be Ok if reading succeeds, and it will
            // be assigned to `content`. that's why we can use it below without needing
            // a `let content = blah blah blah` beforehand.
            { println!("File content length: {}\nNo. of strings matching pattern `{sought_str}` in `{filename}`: {}", content.len(), content.split(sought_str).count() - 1); }
        
            println!("Selected mode: {:?}", args.mode);
        
            // if args.verbose
            // { println!("Verbose logging enabled."); }
        }
    );
}
