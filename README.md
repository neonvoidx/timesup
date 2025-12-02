# timesup

Blazingly fast simple cli timer with Linux notifications using notify-send

## Features

- Simple durations like `1h30m`, `45m`, `30s`, or `1h20m5s`
- Repeat mode: Run timers continuously with `--repeat`
- Get notified via `notify-send` when timer completes
- Set your own notification message with `--msg`
- Interactive notifications: Click "Kill Timer" button in notification to stop repeating timers
- Runs in background as a daemon
- Single instance: Only runs one timer runs at a time

## Installation

### Build from source

```bash
cargo build --release
sudo cp target/release/timesup /usr/local/bin/
```

### Install with cargo

```bash
cargo install --path .
```

## Usage

### Basic timer

```bash
# 5 second timer
timesup 5s
# 30 minute timer
timesup 30m
# 1 hour 45 minute timer
timesup 1h45m
# etc.. 
timesup 2h30m15s
```

### Custom notification message

```bash
timesup 25m --msg "Time to take a break!"
```

### Repeating timer

```bash
# Pomodoro timer - 60 minute work sessions
timesup 60m --repeat --msg "Break time!"
```

### Killing timers

```bash
# Kill from command line, this will kill any running timer
# Or you can click the "Kill Timer" button inside the notification popup
timesup kill
```

## Requirements

- Linux with a notification daemon (e.g., dunst, mako, notification-daemon)
- `notify-send` command (usually from `libnotify` package)

### Installing dependencies

**Ubuntu/Debian:**

```bash
sudo apt install libnotify-bin
```

**Arch Linux:**

```bash
sudo pacman -S libnotify
```

**Fedora:**

```bash
sudo dnf install libnotify
```

## Other info

- pid (while running) file is stored at `/tmp/timesup.pid`
- Error file at `/tmp/timesup.err`
