//! Installing from the live system: the disks to choose from, and the root
//! installer (src/bin/karakulak-install.rs) started through sudo, which the
//! live user may use without a password. It runs as a systemd unit, so it
//! keeps going when the page or this process goes away.

use serde_json::{Value, json};
use std::fs;
use std::os::unix::fs::OpenOptionsExt;
use std::process::Command;

const STATUS: &str = "/run/karakulak-install.json";

pub fn is_live() -> bool {
    std::path::Path::new("/run/live/medium").exists()
}

/// The installer's progress, or null before it started.
fn status() -> Value {
    fs::read_to_string(STATUS)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or(Value::Null)
}

/// Whole disks not in use: the live medium, anything mounted and compressed
/// memory (zram) are left out.
fn disks() -> Result<Vec<Value>, String> {
    let output = Command::new("lsblk")
        .args(["-J", "-b", "-o", "NAME,TYPE,SIZE,RO,MODEL,TRAN,MOUNTPOINTS,PTTYPE,START"])
        .output()
        .map_err(|e| e.to_string())?;
    let tree: Value = serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())?;
    Ok(installable(&tree))
}

/// The disks in `lsblk -J` output a system can go on: not zram, floppy,
/// read-only, empty or in use.
fn installable(tree: &Value) -> Vec<Value> {
    fn mounted(device: &Value) -> bool {
        device["mountpoints"].as_array().is_some_and(|m| m.iter().any(|p| !p.is_null()))
            || device["children"].as_array().is_some_and(|c| c.iter().any(mounted))
    }
    // Older lsblk gives "1"/"0" and sizes as strings.
    let read_only = |d: &Value| d["ro"] == true || d["ro"] == "1";
    let number = |v: &Value| v.as_u64().or_else(|| v.as_str()?.parse().ok()).unwrap_or(0);
    let size = |d: &Value| number(&d["size"]);
    // Room next to the partitions there are; none without a partition table.
    let free = |d: &Value| {
        let sectors = size(d) / 512;
        let last = match d["pttype"].as_str() {
            Some("gpt") => sectors.saturating_sub(34),
            Some("dos") => sectors.saturating_sub(1),
            _ => return 0,
        };
        let parts: Vec<(u64, u64)> = d["children"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|p| (number(&p["start"]), size(p) / 512))
            .collect();
        crate::free_space::largest(&parts, crate::free_space::ALIGN, last).map_or(0, |(_, n)| n * 512)
    };
    tree["blockdevices"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|d| {
            let name = d["name"].as_str().unwrap_or("");
            d["type"] == "disk"
                && !name.starts_with("zram")
                && !name.starts_with("fd")
                && !read_only(d)
                && size(d) > 0
                && !mounted(d)
        })
        .map(|d| {
            json!({
                "name": d["name"],
                "model": d["model"].as_str().unwrap_or("").trim(),
                "size": size(d),
                "free": free(d),
                "usb": d["tran"] == "usb",
            })
        })
        .collect()
}

/// `{"live", "min_size", "disks": [{"name", "model", "size", "free", "usb"}], "status"}`
pub fn info() -> Result<Value, String> {
    let disks = if is_live() { disks()? } else { vec![] };
    Ok(json!({ "live": is_live(), "min_size": crate::free_space::MIN_SIZE, "disks": disks, "status": status() }))
}

/// Starts the installer with the user's choices; `info` shows the progress.
pub fn start(msg: &Value) -> Result<Value, String> {
    if !is_live() {
        return Err("Karakulak is already installed".into());
    }
    if status()["state"] == "running" {
        return Err("the installation is already running".into());
    }
    // The new user gets the live user's groups (sound, video, network...).
    let groups = Command::new("id")
        .arg("-Gn")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).split_whitespace().map(String::from).collect::<Vec<_>>())
        .unwrap_or_default();
    let request = json!({
        "disk": msg["disk"],
        "user": msg["user"],
        "fullname": msg["fullname"],
        "password": msg["password"],
        "hostname": msg["hostname"],
        "free_space": msg["free_space"] == true,
        "encrypt": msg["encrypt"] == true,
        "default_password": msg["default_password"] == true,
        "groups": groups,
    });
    // The password is passed in a file only we (and root) can read.
    let dir = std::env::var_os("XDG_RUNTIME_DIR").ok_or("XDG_RUNTIME_DIR is not set")?;
    let path = std::path::Path::new(&dir).join("karakulak-install-request.json");
    let _ = fs::remove_file(&path);
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&path)
        .and_then(|mut f| std::io::Write::write_all(&mut f, request.to_string().as_bytes()))
        .map_err(|e| e.to_string())?;

    let output = Command::new("sudo")
        .args(["-n", "systemd-run", "--collect", "--unit=karakulak-install", "/usr/sbin/karakulak-install"])
        .arg(&path)
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        let _ = fs::remove_file(&path);
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    // Until the installer writes its first status.
    Ok(json!({ "live": true, "min_size": crate::free_space::MIN_SIZE, "disks": [], "status": { "step": "start", "progress": 0.0, "state": "running" } }))
}

/// `karakulakd --install`: the same request as the page, as JSON on stdin,
/// then waits for the end. For the install test (tests/disk-install-test.sh).
pub fn from_command_line() -> i32 {
    let mut text = String::new();
    let _ = std::io::Read::read_to_string(&mut std::io::stdin(), &mut text);
    let request: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    if let Err(e) = start(&request) {
        println!("failed: {e}");
        return 1;
    }
    loop {
        std::thread::sleep(std::time::Duration::from_secs(5));
        let status = status();
        println!("{status}");
        match status["state"].as_str() {
            Some("done") => return 0,
            Some("failed") => return 1,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_disks_a_system_can_go_on() {
        let tree = json!({"blockdevices": [
            {"name": "fd0", "type": "disk", "size": 4096, "ro": false, "mountpoints": [null]},
            {"name": "sr0", "type": "rom", "size": 2000000000u64, "ro": false, "mountpoints": ["/run/live/medium"]},
            {"name": "zram0", "type": "disk", "size": 4000000000u64, "ro": false, "mountpoints": ["[SWAP]"]},
            {"name": "sdb", "type": "disk", "size": 0, "ro": false, "tran": "usb", "mountpoints": [null]},
            {"name": "sdc", "type": "disk", "size": "32000000000", "ro": "1", "mountpoints": [null]},
            {"name": "sdd", "type": "disk", "size": 32000000000u64, "ro": false, "tran": "usb", "mountpoints": [null],
             "children": [{"name": "sdd1", "type": "part", "mountpoints": ["/media/usb"]}]},
            {"name": "vda", "type": "disk", "size": 21474836480u64, "ro": false, "model": " QEMU ", "mountpoints": [null]},
            {"name": "vdb", "type": "disk", "size": 21474836480u64, "ro": false, "pttype": "gpt", "mountpoints": [null],
             "children": [{"name": "vdb1", "type": "part", "start": 2048, "size": 536870912u64, "mountpoints": [null]},
                          {"name": "vdb2", "type": "part", "start": 1050624, "size": 10737418240u64, "mountpoints": [null]}]}
        ]});
        let disks = installable(&tree);
        let names: Vec<_> = disks.iter().map(|d| d["name"].clone()).collect();
        assert_eq!(names, vec![json!("vda"), json!("vdb")]);
        assert_eq!(disks[0]["model"], "QEMU");
        // No partition table: no room next to anything.
        assert_eq!(disks[0]["free"], 0);
        // 20 GiB minus 0.5 GiB and 10 GiB, less the 1 MiB at each end.
        assert_eq!(disks[1]["free"], 21474836480u64 - 536870912 - 10737418240 - 2 * 1048576);
    }
}
