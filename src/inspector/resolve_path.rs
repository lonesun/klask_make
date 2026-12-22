use std::path::PathBuf;
static USERNAME: &str = std::env!("USER");

pub fn path_to_registry() -> PathBuf
{ // -------------------------------------------------------------------
    // look in the CARGO_HOME global variable first:
    // bug/note: fascinatingly, CARGO_HOME is ONLY set in a transitory manner by cargo itself,
    //           so this variable is not reliable in a production setting. it will ONLY work
    //           if the program is run via `cargo run`, and will NOT work if the binary is run
    //           directly. this is a fascinating quirk that thankfully was discovered early,
    //           and it demonstrates why it is so important to test out a program in a variety
    //           of environments and contexts, so as to uncover such quirks.
    let cargo_home = std::env::var_os("CARGO_HOME")

        .map(PathBuf::from)
        // map the OsString to PathBuf

        .or_else(|| std::env::var_os("LOCAL_CARGO_REGISTRY")
        // .or_else(|| std::env::var_os("USERPROFILE"))
        // fallback if that `map()` fails:

        .map(|found_registry| PathBuf::from(found_registry)));
        // map whatever home dir gets located to PathBuf

    cargo_home.unwrap_or(PathBuf::from("/womp-womp/".to_string() + USERNAME + "/cargo"))
} // -------------------------------------------------------------------

pub fn fetch_registry_source(src: &PathBuf, lib: &str) -> Option<PathBuf>
{
    let prefix = format!("{}-", lib);
    std::fs::read_dir(src).ok()?
        .flatten().map(|e| e.path()).filter(|p| p.is_dir())
        .filter_map(|idx| std::fs::read_dir(idx).ok())
        .flatten().flatten().map(|e| e.path())
        .filter(|p| p.file_name().and_then(|n| n.to_str())
            .and_then(|n| n.strip_prefix(&prefix))
            .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit())))
        .max()
}
