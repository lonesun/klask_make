## Getting Started
Welcome!

This is a diagnostic tool, useful for surfacing file and directory info. I tried to keep it purpose-agnostic so that it can be customised easily.

It leverages the `klask` crate to populate GUI elements, since I wanted a faster way to build the interface over traditional crates like `egui`.

### Customisation

As of `klask` version 1.0.0, here are your options for further customisation:

---

1. Via `klask::Settings`

`Settings` only exposes four options:

- `custom_font`: `Option<&'static [u8]>` — load a custom font.
- `enable_env`, `enable_stdin`, `enable_working_dir` (`Option<String>`) — show or hide those built-in sections and customize their descriptions.

---

2. Indirectly via `clap` attributes

You can influence which widgets are generated and how inputs are structured:

#### Widget types:
- `ValueHint::FilePath`, `DirPath`, `AnyPath`, etc. → renders file/directory picker buttons.
- `ArgEnum` / `possible_values` → renders selectable options instead of free-text fields.
- Flags (`bool`) → checkboxes; `Vec<T>` / multiple occurrences → add/remove list inputs.

#### Organization & copy:
**Subcommands** create separate selectable command sections/tabs.
- `about` / `help` / `long_help` and `default_value` populate labels, descriptions, and default field values.

#### Argument declaration order affects the vertical order of fields.

---

3. Output pane (`klask::output`)

You can render progress bars in the output view via `klask::output`, in addition to standard **stdout** (output) /**stderr** (errors).

---

## Reflections
Even though `klask` is simple, in theory it shouldn't matter all that much because what really matters is how you handle the arguments and events in your app.

If you actually do need real layout control, your options are:

**Small tweaks**: Fork or vendor `klask` — it's a fairly compact `egui` wrapper, so modifying its `update()` layout code is straightforward.
**Full control**: Build directly on `eframe`/`egui` (or another Rust GUI crate like `iced` or `slint`) and reuse your core logic/types instead of generating the UI from `clap`.

The idea is that you should be able to get an app running with minimal fuss, because when you get right down to it, software is more about the data science than the user interface. Lots of developers fall into a trap of overthinking the interface, rather than focusing on the core logic, so the primary benefit of `klask` is that it lets you focus on the core logic, and only once you have that, you can either tweak `klask` or move to a full GUI framework with a strong logical basis to build out a more professional user interface.

## References

### Core Logic 
- [`klask` on crates.io](https://crates.io/crates/klask)
- [`clap` on crates.io](https://crates.io/crates/clap)

### GUI Libraries
- [`egui` on crates.io](https://crates.io/crates/egui)
- [`druid` on crates.io](https://crates.io/crates/druid)
- [`xilem` on crates.io](https://crates.io/crates/xilem)

### Windowing
- [`winit` on crates.io](https://crates.io/crates/winit)
- [`wayland-client` on crates.io](https://crates.io/crates/wayland-client)
- [`x11` on crates.io](https://crates.io/crates/x11)
- [`cocoa` on crates.io](https://crates.io/crates/cocoa)
- [`wry` on crates.io](https://crates.io/crates/wry)

## Notes
As of 2026, `klask` still utilises a 2021-era `winit` and `wayland-client` setup. To run the program on a modern display (i.e. if `cargo run` throws a `wayland-client error`), then you can set an enviroment variable yourself. Run this instead:

```bash
WINIT_UNIX_BACKEND=x11 cargo run
```

### Follow-up
If `initialize_winit_backend();` (defined in `lib.rs`, unless it has since moved) is called at the top of `main()` now, then the above environment variable will no longer be needed; `cargo run` can be used directly.

Happy coding! `٩(˶ˆᗜˆ˵)و`
