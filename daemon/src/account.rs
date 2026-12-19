//! The user's password (and the disk's, when the system is encrypted with
//! it), and what Settings → About shows.

use serde_json::{Value, json};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::process::{Command, Stdio};

/// The encrypted system's name in /etc/crypttab (see karakulak-install).
const CRYPT_NAME: &str = "karakulak_root";

/// Runs `program` with `input` on stdin; the error is its last message line.
fn feed(program: &str, args: &[&str], input: &[u8]) -> Result<(), String> {
    let mut child = Command::new(program)
        .args(args)
        .env("LC_ALL", "C")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{program}: {e}"))?;
    child.stdin.take().unwrap().write_all(input).map_err(|e| e.to_string())?;
    let output = child.wait_with_output().map_err(|e| e.to_string())?;
    if output.status.success() {
        return Ok(());
    }
    let text = String::from_utf8_lossy(&output.stderr).into_owned() + &String::from_utf8_lossy(&output.stdout);
    Err(text.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("failed").trim().to_string())
}

/// The encrypted system partition, from /etc/crypttab.
fn encrypted_disk() -> Option<String> {
    let crypttab = std::fs::read_to_string("/etc/crypttab").ok()?;
    let source = crypttab.lines().find_map(|l| {
        let mut fields = l.split_whitespace();
        (fields.next()? == CRYPT_NAME).then(|| fields.next().map(String::from))?
    })?;
    let uuid = source.strip_prefix("UUID=")?;
    Some(format!("/dev/disk/by-uuid/{uuid}"))
}

/// Put there by the virtual machine images, whose password everyone knows
/// (see scripts/build-vm-images.sh): the welcome page asks for a new one.
fn default_password_marker() -> Option<std::path::PathBuf> {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config")))?;
    Some(config.join("karakulak/change-password"))
}

/// `{"encrypted", "default_password"}`: whether changing the password
/// changes the disk's too, and whether it is still the image's known one.
pub fn info() -> Value {
    json!({
        "encrypted": encrypted_disk().is_some(),
        "default_password": default_password_marker().is_some_and(|m| m.exists()),
    })
}

/// Changes the password; on an encrypted system the disk's as well.
pub fn change_password(old: &str, new: &str) -> Result<Value, String> {
    if new.is_empty() || new.contains('\n') || old.contains('\n') {
        return Err("invalid password".into());
    }
    // passwd checks the old password itself and refuses weak new ones.
    feed("passwd", &[], format!("{old}\n{new}\n{new}\n").as_bytes()).map_err(|e| {
        if e.contains("Authentication token manipulation error") || e.contains("authentication failure") {
            "wrong password".to_string()
        } else {
            e
        }
    })?;
    if let Some(disk) = encrypted_disk() {
        // The new key goes in a file only we can read; sudo takes the old
        // password from the first line, cryptsetup the old key from the rest.
        let dir = std::env::var_os("XDG_RUNTIME_DIR").ok_or("XDG_RUNTIME_DIR is not set")?;
        let key = std::path::Path::new(&dir).join("karakulak-new-key");
        let _ = std::fs::remove_file(&key);
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&key)
            .and_then(|mut f| f.write_all(new.as_bytes()))
            .map_err(|e| e.to_string())?;
        let result = feed(
            "sudo",
            &["-k", "-S", "-p", "", "cryptsetup", "luksChangeKey", "--key-file", "-", &disk, &key.to_string_lossy()],
            format!("{new}\n{old}").as_bytes(),
        );
        let _ = std::fs::remove_file(&key);
        result.map_err(|e| format!("the disk password stayed the old one: {e}"))?;
    }
    if let Some(marker) = default_password_marker() {
        let _ = std::fs::remove_file(marker);
    }
    Ok(Value::Null)
}

fn read(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_default().trim().to_string()
}

/// `{"version", "system", "kernel", "computer", "cpu", "cores", "memory",
///   "disk": {"used", "total"}, "firefox"}`
pub fn about() -> Result<Value, String> {
    let system = read("/etc/os-release")
        .lines()
        .find_map(|l| l.strip_prefix("PRETTY_NAME=").map(|v| v.trim_matches('"').to_string()))
        .unwrap_or_default();
    let cpu = read("/proc/cpuinfo")
        .lines()
        .find_map(|l| l.strip_prefix("model name").and_then(|v| v.split_once(':')).map(|(_, v)| v.trim().to_string()))
        .unwrap_or_default();
    let memory = read("/proc/meminfo")
        .lines()
        .find_map(|l| l.strip_prefix("MemTotal:"))
        .and_then(|v| v.split_whitespace().next()?.parse::<u64>().ok())
        .map_or(0, |kb| kb * 1024);
    // "LENOVO ThinkPad X1 Carbon"; virtual machines and boards often say
    // "To be filled by O.E.M.", which is no use to anyone.
    let computer = [read("/sys/class/dmi/id/sys_vendor"), read("/sys/class/dmi/id/product_name")]
        .into_iter()
        .filter(|s| !s.is_empty() && !s.contains("O.E.M") && !s.eq_ignore_ascii_case("System Product Name"))
        .collect::<Vec<_>>()
        .join(" ");
    let output = |program: &str, args: &[&str]| {
        Command::new(program)
            .args(args)
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default()
    };
    let (used, total) = crate::tasks::disk_usage("/").unwrap_or((0, 0));
    Ok(json!({
        "version": crate::version(),
        "system": system,
        "kernel": output("uname", &["-r"]),
        "computer": computer,
        "cpu": cpu,
        "cores": std::thread::available_parallelism().map_or(1, |n| n.get()),
        "memory": memory,
        "disk": { "used": used, "total": total },
        "firefox": output("firefox", &["--version"]).trim_start_matches("Mozilla Firefox ").to_string(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_passwords_that_break_the_input() {
        assert!(change_password("old", "").is_err());
        assert!(change_password("old", "a\nb").is_err());
    }
}
