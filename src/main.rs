use clap::{Parser, ValueEnum, ValueHint};
use klask::Settings;
use std::path::PathBuf;


/// Placeholder app name and description. ------------------------
static APP_NAME : &str = "Placeholder App Name";
static APP_ABOUT: &str = "Describe your program's purpose here.";
// ---------------------------------------------------------------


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
    #[clap(short, long)] verbose: bool,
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
    klask::run_derived::<Args, _>       // <- <C, F>(settings: Settings, f: F) where C: IntoApp + FromArgMatches, F: FnOnce(C)
    (Settings::default(),                                   // todo: enable custom fonts: pub custom_font: Option<&'static [u8]>
    // --------------------------
        |args|
    // --------------------------
        {
            println!("Selected file: {}", args.file.display());

            if let Some(dir) = &args.directory 
            { println!("Selected directory: {}", dir.display()); }
        
            println!("Selected mode: {:?}", args.mode);
        
            if args.verbose
            { println!("Verbose logging enabled."); }
        }
    );
}
