mod app;
mod common;
mod config;
mod constants;
mod events;
mod logging;

mod args;
mod duration;
mod storage;
mod terminal;
mod utils;
mod widgets;

#[cfg(feature = "sound")]
mod sound;

use app::{App, FromAppArgs};
use args::{Args, LOG_DIRECTORY_DEFAULT_MISSING_VALUE};
use clap::Parser;
use color_eyre::Result;
use config::Config;
use std::path::PathBuf;
use storage::{AppStorage, Storage};

#[tokio::main]
async fn main() -> Result<()> {
    let cfg = Config::init()?;

    color_eyre::install()?;

    let args = Args::parse();
    let custom_log_dir: Option<Option<&PathBuf>> = if let Some(path) = &args.log {
        if path.ne(PathBuf::from(LOG_DIRECTORY_DEFAULT_MISSING_VALUE).as_os_str()) {
            // (2)
            Some(Some(path))
        } else {
            // (3)
            Some(None)
        }
    } else {
        // (1)
        None
    };

    if let Some(log_dir) = custom_log_dir {
        let dir: PathBuf = log_dir.unwrap_or(&cfg.log_dir).to_path_buf();
        logging::Logger::new(dir).init()?;
    }

    let mut terminal = terminal::setup()?;
    let events = events::Events::new();

    let storage = Storage::new(cfg.data_dir);
    let stg = if args.reset {
        AppStorage::default()
    } else {
        storage.load().unwrap_or_default()
    };

    let app_storage = App::from(FromAppArgs {
        args,
        stg,
        app_tx: events.get_app_event_tx(),
    })
    .run(&mut terminal, events)
    .await?
    .to_storage();
    storage.save(app_storage)?;

    terminal::teardown()?;

    Ok(())
}
