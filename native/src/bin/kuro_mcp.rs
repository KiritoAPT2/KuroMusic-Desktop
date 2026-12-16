//! Console stdio MCP bridge binary for KuroMusic Desktop (`kuro-mcp`).

fn main() {
    if let Err(err) = kuro_native::run_mcp_bridge() {
        eprintln!("{err}");
        std::process::exit(1);
    }
}
