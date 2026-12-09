use std::borrow::Cow;
use std::path::PathBuf;

use clap::Parser;
use scheme_3d::serve::{run_dev_server, DevServerConfig};

mod embedded_wasm {
    include!(concat!(env!("OUT_DIR"), "/embedded_web_wasm.rs"));
}

#[derive(Parser, Debug)]
#[command(
    name = "scheme_3d_serve",
    version,
    about = "Self-contained WebAssembly hot-reload dev server for scheme_3d projects"
)]
struct ServeCliArgs {
    /// Directory containing Scheme scripts and project assets
    #[arg(default_value = ".")]
    script_dir: PathBuf,

    /// Entry Scheme file relative to script_dir
    #[arg(long, default_value = "main.scm")]
    entry: String,

    /// Bind host address
    #[arg(long, default_value = "127.0.0.1")]
    host: String,

    /// Bind TCP port
    #[arg(short, long, default_value_t = 8080)]
    port: u16,
}

#[tokio::main]
async fn main() {
    let args = ServeCliArgs::parse();
    let cfg = DevServerConfig::new(
        args.script_dir,
        Cow::Borrowed(embedded_wasm::EMBEDDED_WEB_WASM),
    )
    .with_entry_file(args.entry)
    .with_host(args.host)
    .with_port(args.port);

    if let Err(err) = run_dev_server(cfg).await {
        eprintln!("[scheme_3d_serve] Error: {err}");
        std::process::exit(1);
    }
}
