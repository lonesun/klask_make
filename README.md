## Notes

As of 2026, `klask` still utilises a 2021-era `winit` and `wayland-client` setup. To run the program on a modern display (i.e. if `cargo run` throws a `wayland-client error`), then you can set an enviroment variable yourself. Run this instead:

```bash
WINIT_UNIX_BACKEND=x11 cargo run
```

### Follow-up
If `initialize_winit_backend();` (defined in `lib.rs`, unless it has since moved) is called at the top of `main()` now, then the above environment variable will no longer be needed; `cargo run` can be used directly.
