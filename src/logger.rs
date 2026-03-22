use std::fs::File;

use log::LevelFilter;
use simplelog::{CombinedLogger, Config, TermLogger, WriteLogger};

pub fn init(path: &str) {
    CombinedLogger::init(vec![
        TermLogger::new(
            LevelFilter::Info,
            Config::default(),
            simplelog::TerminalMode::Mixed,
            simplelog::ColorChoice::Auto,
        ),
        WriteLogger::new(
            LevelFilter::Debug,
            Config::default(),
            File::create(path).expect("couldn't create log file"),
        ),
    ])
    .expect("Failed to initialize Logger");
}
