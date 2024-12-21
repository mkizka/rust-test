use crate::arg::Args;
use anyhow::Result;
use log::{error, info};
use crate::context::Context;

pub trait Action {
    fn condition(&self) -> bool;
    fn process(&self, context: &mut Context) -> Result<()>;

    fn run(&self, task: &crate::yaml::TaskDefinition, args: &Args, context: &mut Context) {
        if self.condition() {
            if args.dry_run {
                info!(
                    "[DRY-RUN] Condition met for task '{}', action would be executed.",
                    task.name
                );
            } else {
                info!("Executing task '{}'", task.name);
                if let Err(e) = self.process(context) {
                    error!("Task '{}' failed: {}", task.name, e);
                }
            }
        } else {
            info!("Condition not met for task '{}', skipping.", task.name);
        }
    }
}
