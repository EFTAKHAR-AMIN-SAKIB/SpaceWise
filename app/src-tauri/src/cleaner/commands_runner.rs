use std::os::windows::process::CommandExt;
use std::process::Command;

use crate::error::AppError;
use crate::models::CommandRunResult;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const ALLOWLISTED_COMMANDS: &[(&str, &str, &[&str])] = &[
    ("npm cache clean --force", "npm.cmd", &["cache", "clean", "--force"]),
    ("pnpm store prune", "pnpm.cmd", &["store", "prune"]),
    ("pip cache purge", "pip", &["cache", "purge"]),
    ("yarn cache clean", "yarn.cmd", &["cache", "clean"]),
    ("uv cache clean", "uv", &["cache", "clean"]),
    ("docker system prune -f", "docker", &["system", "prune", "-f"]),
];

pub fn run_allowlisted_command(command: &str) -> Result<CommandRunResult, AppError> {
    let trimmed = command.trim();
    let Some((_, program, args)) = ALLOWLISTED_COMMANDS
        .iter()
        .find(|(allowed, _, _)| *allowed == trimmed)
    else {
        return Err(AppError::InvalidInput(format!(
            "Command '{trimmed}' is not in the SpaceWise allowlist."
        )));
    };

    let output = Command::new(program)
        .args(*args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| AppError::Internal(format!("Failed to run '{trimmed}': {e}")))?;

    Ok(CommandRunResult {
        command: trimmed.to_string(),
        success: output.status.success(),
        stdout: String::from_utf8_lossy(&output.stdout).to_string(),
        stderr: String::from_utf8_lossy(&output.stderr).to_string(),
    })
}
