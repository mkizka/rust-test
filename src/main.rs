mod actions;
mod arg;
mod context;
mod yaml;

use actions::create_action;
use anyhow::Result;
use arg::read_args;
use context::Context;
use log::info;
use std::env;
use yaml::read_yaml;

fn main() -> Result<()> {
    env::set_var("RUST_LOG", "info");
    env_logger::init();

    let args = read_args();
    let yaml = read_yaml(&args.file)?;
    let mut context = Context::new();

    info!("Starting task execution");
    for task in &yaml.tasks {
        create_action(&task).run(task, &args, &mut context);
    }

    Ok(())
}
