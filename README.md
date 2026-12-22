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



It's still pretty basic, but it helps to get a quick overview of the public API of any crate that's in your local registry.

Happy coding! `٩(˶ˆᗜˆ˵)و`
