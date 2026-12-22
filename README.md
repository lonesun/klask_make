Welcome!

This is a general-purpose command-line tool, but wrapped in a handy UI, since some command-line tasks are easier with a GUI, especially when they are long and tedious to type out manually. I tried to keep it purpose-agnostic so that it can be customised easily, but this branch focuses on `cargo` and the **cargo registry** in particular, since that is the first purpose that arose organically.

It leverages the `klask` crate to populate GUI elements, since I wanted a faster way to build the interface over traditional crates like `egui`.

## Getting started

In `src/inspector/mod.rs` you'll find the main logic for inspecting **cargo libraries**, mainly through the `Inspector` struct. However, it's really just a wrapper around a few basic file system operations.

You will need to have `ripgrep` installed to use the inspector features, as it relies on the `rg` command to surface data about the library/crate. You can install it with:

```sh
cargo install ripgrep
```

Once you have it installed, you can either run `rg` manually, like so:

```sh
rg -n "^pub (struct|enum|trait|fn|type)\b" {registry_path}/src
```

Or use the inspector in the UI:

![Demo](demo.png)

It's still pretty basic, but it helps to get a quick overview of the public API of any crate that's in your local registry.

Happy coding! `٩(˶ˆᗜˆ˵)و`

## Known issues

- `CARGO_HOME` detection is unreliable outside the child process instantiated by `cargo` itself (ie. `cargo run`, `cargo build`, `cargo test`, etc.), and I don't currently know the best workaround, so for the time being, you can set an environment variable manually. As I've had to reckon, this is by no means a perfect solution. Here are some of your options:

1. Setting up a variable in `fish` (won't persist across new sessions, and won't even be accessible from non-fish shells or separately loaded binary files):

```sh
set -Ux LOCAL_CARGO_REGISTRY "/home/$USER/.cargo"
```

2. Setting it in bash (persistent across sessions):

```bash
export LOCAL_CARGO_REGISTRY="/home/$USER/.cargo"
```

3. Setting a variable in Windows (persistent across sessions):

```powershell
setx LOCAL_CARGO_REGISTRY "%USERPROFILE%\.cargo"
```

Since `fish` is what I use personally, the workaround I uncovered involves creating a `cargo.conf` file in `/home/$USER/.config/environment.d/`, with the following line:

```conf
LOCAL_CARGO_REGISTRY="/home/$USER/.cargo"
```

You will then need to log out and back in for it to take effect.

Is it ideal? Not really, but it works for the time being.

Is it hacky? Absolutely.

### Summary

This will allow the tool to locate your local cargo registry correctly when running the program from its binary, but it's hacky, so please feel free to submit a pull request if you have a better idea.

Originally, I didn't even know that `CARGO_HOME` was so context-dependent, which caused some confusion when testing the tool outside of `cargo run`. But hey, that's why it pays to test out software in different contexts and on different machines, because it's only really ever possible to create stable, production-ready software if this way is followed.
