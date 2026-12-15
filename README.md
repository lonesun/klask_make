## Notes

As of 2026, `klask` still utilises a 2021-era `winit` and `wayland-client` setup. To run the program on a modern display (if `cargo run` throws a `wayland-client error`), then you can set an enviroment variable yourself. Run this instead:

```bash
WINIT_UNIX_BACKEND=x11 cargo run
```
