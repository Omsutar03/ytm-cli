use std::{
    io::{self, Write},
    process::Command,
};

fn check_dependency(name: &str) {
    if is_installed(name) {
        println!("{name} is installed")
    } else {
        print!("{name} is not installed! Want to install it? (y/n): ");
        // Flush stdout so prompt appears before waiting for input
        io::stdout().flush().unwrap();

        if prompt_y_n() {
            install_dependency(name);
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

fn install_dependency(name: &str) {
    match Command::new("sudo")
        .arg("pacman")
        .arg("-S")
        .arg(name)
        .status()
    {
        Ok(status) if status.success() => println!("{name} installed."),
        Ok(_) => println!("Installation of {name} failed."),
        Err(e) => {
            println!("Could not run installer for {name}: {e}")
        }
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
