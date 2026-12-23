use std::{
    env,
    io::{self, Write},
    process::Command,
};

const LINUX_PM_CMDS: [(&str, &[&str]); 5] = [
    ("pacman", &["-S", "--noconfirm"]),
    ("apt", &["install", "-y"]),
    ("dnf", &["install", "-y"]),
    ("zypper", &["install", "-y"]),
    ("apk", &["add"]),
];

fn check_dependency(name: &str) {
    if is_installed(name) {
        println!("{name} is already installed")
    } else {
        print!("{name} is not installed! Want to install it? (y/n): ");
        // Flush stdout so prompt appears before waiting for input
        io::stdout().flush().unwrap();

        if prompt_y_n() {
            install_dependency(name);
            // Option A: the app's single verdict — verify, don't trust the installer
            if is_installed(name) {
                println!("{name} is ready.");
            } else {
                println!(
                    "{name} still isn't working after the install attempt. Re-launch your terminal."
                );
            }
        } else {
            println!(
                "Skipping installation! Application won't work with absence of core dependency."
            )
        }
    }
}

fn is_installed(name: &str) -> bool {
    match Command::new(name).arg("--version").output() {
        Ok(_o) => true,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
        Err(e) => {
            println!("Error checking {name}: {e}");
            false
        }
    }
}

fn report_install(result: io::Result<std::process::ExitStatus>, name: &str) {
    match result {
        Ok(status) if status.success() => {}
        Ok(_) => println!("Installation of {name} failed. You may need to install it manually."),
        Err(e) => println!("Could not run installer for {name}: {e}"),
    }
}

fn install_dependency(name: &str) {
    // Platform and package manager specific commands
    match env::consts::OS {
        "linux" => {
            let found = LINUX_PM_CMDS.iter().find(|(pm, _)| is_installed(pm));
            match found {
                Some(&(manager, verbs)) => {
                    let result = Command::new("sudo")
                        .arg(manager)
                        .args(verbs)
                        .arg(name)
                        .status();
                    report_install(result, name);
                }
                None => println!("No known package manager found. Please install {name} manually."),
            }
        }
        "macos" => {
            if is_installed("brew") {
                let result = Command::new("brew").arg("install").arg(name).status();
                report_install(result, name);
            } else {
                println!("Homebrew not found. Please install {name} manually.");
            }
        }
        "windows" => {
            if is_installed("winget") {
                let package_id = match name {
                    "mpv" => Some("mpv-player.mpv-CI.MSVC"),
                    "yt-dlp" => Some("yt-dlp.yt-dlp"),
                    _ => None,
                };

                match package_id {
                    Some(id) => {
                        let result = Command::new("winget")
                            .args([
                                "install",
                                "--id",
                                id,
                                "-e",
                                "--silent",
                                "--accept-package-agreements",
                                "--accept-source-agreements",
                            ])
                            .status();
                        report_install(result, name);
                    }
                    None => {
                        println!("No winget mapping for {name}. Please install {name} manually.")
                    }
                }
            } else {
                println!("winget not found. Please install {name} manually.");
            }
        }
        _ => println!("Could not install {name}. Please install {name} manually."),
    }
}

fn prompt_y_n() -> bool {
    let mut input = String::new();
    loop {
        input.clear();

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");

        match input.trim().to_lowercase().as_str() {
            "y" | "yes" => return true,
            "n" | "no" => return false,
            _ => println!("Invalid input. Please input yes/y or no/no."),
        }
    }
}

fn main() {
    println!("Welcome to ytm-cli!");

    check_dependency("mpv");
    check_dependency("yt-dlp");
}
