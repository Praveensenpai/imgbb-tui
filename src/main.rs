mod api;
mod cli;
mod domain;
mod infra;
mod self_update;
mod ui;

use anyhow::Result;
use cli::app::App;

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).is_some_and(|a| a == "update") {
        let yes = args.iter().skip(2).any(|a| a == "-y" || a == "--yes");
        self_update::run_update_cli(yes).map_err(|e| anyhow::anyhow!(e))?;
        return Ok(());
    }
    let update_rx = self_update::spawn_background_check();
    let mut app = App::new()?;
    let res = app.run().await;
    self_update::report_if_ready(update_rx);
    res
}
