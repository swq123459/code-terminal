use std::env;
use std::io;

fn main() -> io::Result<()> {
    if env::var_os("CARGO_CFG_WINDOWS").is_some() {
        winresource::WindowsResource::new()
            .set_icon("assets/code-terminal.ico")
            .compile()?;
    }
    Ok(())
}