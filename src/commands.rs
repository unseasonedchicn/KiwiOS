use std::process::Command;
use std::thread;
use std::time::Duration;

pub fn runinstallstart() {
    println!("Running commands... This may take a while");
    println!("Do not power down system!");
    thread::sleep(Duration::from_secs(1));
    println!("Running.. ");
    let output = Command::new("lsblk")
        .arg("-l")
        .arg("-a") // Or use .args(["-l", "-a"])
        .output()
        .expect("Failed to execute command");

    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        println!("Output:\n{}", stdout);
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        eprintln!("Error:\n{}", stderr);
    }
}