#![windows_subsystem = "windows"]
use std::env;
use std::path::PathBuf;
use std::process::Command;
use winreg::RegKey;
use winreg::enums::HKEY_CLASSES_ROOT;

const NEW_WINDOW_FLAG: &str = "-n";
const PROFILE_FLAG: &str = "--profile";
const PROFILE_NAME: &str = "Terminal";

fn main() -> anyhow::Result<()> {
    let code_path = get_vscode_path()?;
    println!("vscode: {:?}", code_path);

    let args: Vec<String> = env::args().skip(1).collect();
    launch_vscode(&code_path, &args)?;
    Ok(())
}

fn get_vscode_path() -> anyhow::Result<PathBuf> {
    let hkcr = RegKey::predef(HKEY_CLASSES_ROOT);
    let key = hkcr
        .open_subkey("vscode\\shell\\open\\command")
        .map_err(|e| anyhow::anyhow!("Fail to open registry key, error: {}", e))?;

    let cmd_value: String = key
        .get_value("")
        .map_err(|e| anyhow::anyhow!("Fail to read registry value, error: {}", e))?;

    // Extract the executable path from the command string
    // Expected format: "D:\path\to\Code.exe" "--open-url" "--" "%1"
    let path_str = cmd_value
        .split('"')
        .nth(1)
        .ok_or_else(|| anyhow::anyhow!("Fail to extract executable path from registry command"))?;

    Ok(PathBuf::from(path_str))
}

fn launch_vscode(code_path: &PathBuf, args: &[String]) -> anyhow::Result<()> {
    let mut cmd = Command::new(code_path);
    cmd.arg(NEW_WINDOW_FLAG).arg(PROFILE_FLAG).arg(PROFILE_NAME);

    for arg in args {
        cmd.arg(arg);
    }

    cmd.spawn()
        .map_err(|e| anyhow::anyhow!("Fail to spawn VS Code process, error: {}", e))?;

    Ok(())
}
