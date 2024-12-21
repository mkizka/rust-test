use anyhow::Result;
use log::info;
use serde::Deserialize;
use std::process::Command;

use super::traits::Action;
use crate::context::Context;

#[derive(Deserialize, Clone)]
pub struct ShellActionArgs {
    pub command: String,
}

pub struct ShellAction {
    args: ShellActionArgs,
    task_id: String,
}

impl ShellAction {
    pub fn new(args: ShellActionArgs, task_id: String) -> Self {
        Self { args, task_id }
    }
}

impl Action for ShellAction {
    fn condition(&self) -> bool {
        true
    }

    fn process(&self, context: &mut Context) -> Result<()> {
        let output = if cfg!(target_os = "windows") {
            Command::new("cmd")
                .args(["/C", &self.args.command])
                .output()?
        } else {
            Command::new("sh")
                .args(["-c", &self.args.command])
                .output()?
        };

        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        context.set_output(&self.task_id, stdout);

        info!("Executed command: {}", self.args.command);

        if !output.stdout.is_empty() {
            info!("stdout: {}", String::from_utf8_lossy(&output.stdout));
        }
        if !output.stderr.is_empty() {
            info!("stderr: {}", String::from_utf8_lossy(&output.stderr));
        }

        Ok(())
    }
}
