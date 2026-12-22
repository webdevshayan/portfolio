use std::process::ExitCode;

/// Local development entry point. `cargo run --release` serves the whole
/// application on 127.0.0.1:8000, exactly as the Laravel Rust docs describe.
/// Static assets (`assets/`, `fonts/`, `favicon.png`, ...) are served by the
/// CDN in production; locally, copy them into `public/` first if you need
/// them alongside the server.
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> ExitCode {
    app::configure().run()
}
