mod api;
mod cli;
mod domain;
mod infra;
const UPDATE: koushin::UpdateConfig = koushin::UpdateConfig::new(
    "Praveensenpai/imgbb-tui",
    "imgbb-tui",
    env!("CARGO_PKG_VERSION"),
    "IMGBB_TUI_NO_UPDATE_CHECK",
)
.with_preferred_asset(koushin::PreferredAsset::linux_x86_64(
    "imgbb-tui-x86_64-linux.tar.gz",
));
mod ui;

use anyhow::Result;
use cli::app::App;

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).is_some_and(|a| a == "update") {
        let yes = args.iter().skip(2).any(|a| a == "-y" || a == "--yes");
        koushin::run_update_cli(&UPDATE, yes).map_err(|e| anyhow::anyhow!(e))?;
        return Ok(());
    }
    let update_rx = koushin::spawn_background_check(&UPDATE);
    let mut app = App::new()?;
    let res = app.run().await;
    koushin::report_if_ready(&UPDATE, update_rx);
    res
}
