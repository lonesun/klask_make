use std::path::PathBuf;
static USERNAME: &str = std::env!("USER");

pub fn path_to_registry() -> PathBuf
{ // -------------------------------------------------------------------
    // look in the CARGO_HOME global variable first:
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
