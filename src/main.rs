use clap::{Parser, Subcommand};
use daemonize::Daemonize;
use nix::sys::signal::{self, Signal};
use nix::unistd::Pid;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, exit};
use std::thread;
use std::time::Duration;

#[derive(Parser)]
#[command(name = "timesup")]
#[command(about = "A simple timer CLI that sends notifications")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// Time duration (e.g., 1h20m5s, 5s, 20m5s)
    #[arg(value_parser = parse_duration)]
    duration: Option<Duration>,

    #[arg(long, default_value_t = false)]
    repeat: bool,

    #[arg(long)]
    msg: Option<String>,
}

#[derive(Subcommand)]
enum Commands {
    Kill,
}

fn parse_duration(s: &str) -> Result<Duration, String> {
    let mut total_secs = 0u64;
    let mut current_num = String::new();

    for c in s.chars() {
        if c.is_ascii_digit() {
            current_num.push(c);
        } else if !current_num.is_empty() {
            let num: u64 = current_num.parse().map_err(|_| "Invalid number")?;
            match c {
                'h' => total_secs += num * 3600,
                'm' => total_secs += num * 60,
                's' => total_secs += num,
                _ => return Err(format!("Invalid time unit: {}", c)),
            }
            current_num.clear();
        } else {
            return Err(format!("Invalid format at character: {}", c));
        }
    }

    if !current_num.is_empty() {
        return Err("Number without unit".to_string());
    }

    if total_secs == 0 {
        return Err("Duration must be greater than 0".to_string());
    }

    Ok(Duration::from_secs(total_secs))
}

fn get_pid_file() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push("timesup.pid");
    path
}

fn kill_existing_timer() -> Result<(), String> {
    let pid_file = get_pid_file();

    if !pid_file.exists() {
        return Err("No running timer found".to_string());
    }

    let pid_str =
        fs::read_to_string(&pid_file).map_err(|e| format!("Failed to read PID file: {}", e))?;

    let pid: i32 = pid_str.trim().parse().map_err(|_| "Invalid PID in file")?;

    match signal::kill(Pid::from_raw(pid), Signal::SIGTERM) {
        Ok(_) => {
            fs::remove_file(&pid_file).ok();
            send_warning_notification("Timer killed!");
            println!("Timer killed successfully");
            Ok(())
        }
        Err(_) => {
            fs::remove_file(&pid_file).ok();
            Err("Timer process not found (cleaned up stale PID file)".to_string())
        }
    }
}

fn check_existing_timer() -> Result<(), String> {
    let pid_file = get_pid_file();

    if pid_file.exists() {
        let pid_str = fs::read_to_string(&pid_file).ok();
        if let Some(pid_str) = pid_str
            && let Ok(pid) = pid_str.trim().parse::<i32>()
            && signal::kill(Pid::from_raw(pid), None).is_ok()
        {
            return Err("A timer is already running. Use 'timesup kill' to stop it.".to_string());
        }
        fs::remove_file(&pid_file).ok();
    }

    Ok(())
}

fn send_warning_notification(message: &str) {
    Command::new("notify-send")
        .arg("-u")
        .arg("critical")
        .arg("timesup")
        .arg(message)
        .output()
        .ok();
}

fn run_timer(duration: Duration, repeat: bool, message: String) {
    let pid_file = get_pid_file();
    let pid = std::process::id();
    fs::write(&pid_file, pid.to_string()).ok();

    loop {
        thread::sleep(duration);

        let output = Command::new("notify-send")
            .arg("-A")
            .arg("kill=Kill Timer")
            .arg("TimesUp")
            .arg(&message)
            .output();

        if let Ok(output) = output
            && let Ok(response) = String::from_utf8(output.stdout)
            && response.trim() == "kill"
        {
            send_warning_notification("Timer killed!");
            break;
        }

        if !repeat {
            break;
        }
    }

    fs::remove_file(&pid_file).ok();
}

fn main() {
    let cli = Cli::parse();

    if let Some(Commands::Kill) = cli.command {
        match kill_existing_timer() {
            Ok(_) => exit(0),
            Err(e) => {
                eprintln!("Error: {}", e);
                exit(1);
            }
        }
    }

    let duration = match cli.duration {
        Some(d) => d,
        None => {
            eprintln!("Error: Duration is required (e.g., 1h20m5s, 5s, 20m5s)");
            exit(1);
        }
    };

    if let Err(e) = check_existing_timer() {
        eprintln!("Error: {}", e);
        exit(1);
    }

    let stdout = fs::File::create("/tmp/timesup.out").ok();
    let stderr = fs::File::create("/tmp/timesup.err").ok();

    let daemonize = Daemonize::new()
        .pid_file(get_pid_file())
        .stdout(stdout.unwrap())
        .stderr(stderr.unwrap());

    let message = cli.msg.unwrap_or_else(|| "Timer finished!".to_string());

    match daemonize.start() {
        Ok(_) => {
            run_timer(duration, cli.repeat, message);
        }
        Err(e) => {
            eprintln!("Failed to daemonize: {}", e);
            exit(1);
        }
    }
}
