pub fn check_env(env: &str) {
    if let Some(val) = std::env::var_os(env) {
        println!("`{}` is set to `{:?}`", env, val);
    } else { println!("`{}` environment variable is not set", env); }
}
