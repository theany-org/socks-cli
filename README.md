# socks-cli — Dante SOCKS5 Proxy Manager

A terminal-based management panel for [Dante](https://www.inet.no/dante/) (`danted`) SOCKS5 proxy servers on Ubuntu/Debian. Built with Rust and [`ratatui`](https://ratatui.rs/).

Manage proxy users, control the service, inspect configuration, and tail live logs — all from one interactive TUI.

---

## Screenshot

```
╭──────────────────────╮╭─────────────────────────────────────────────────────────────────────╮
│  ◈ DANTE PROXY MANAGER ││  [1] Users   [2] Status   [3] Config   [4] Logs                    │
╰──────────────────────╯╰─────────────────────────────────────────────────────────────────────╯
╭─ Users  3 users ─────────────────────────────────────────────────────────────────────────────╮
│  #      Username             UID        Shell         Status                                  │
│                                                                                               │
│ ▶ 1    alice                1001       nologin       ● active                                 │
│   2    bob                  1002       nologin       ● active                                 │
│   3    charlie              1003       nologin       ● locked                                 │
╰──────────────────────────────────────────────────────────────────────────────────────────────╯
╭──────────────────────────────────────────────────────────────────────────────────────────────╮
│  Tab switch tab   ↑↓ select   a add user   d delete   p password   r refresh   q quit  ● RUNNING
╰──────────────────────────────────────────────────────────────────────────────────────────────╯
```

---

## Features

- **User Management** — Add, delete, and change passwords for SOCKS5 proxy users (system users via `useradd` / `userdel` / `chpasswd`)
- **Service Control** — Start, stop, and restart `danted` via `systemctl` without leaving the panel
- **Config Viewer** — Syntax-highlighted viewer for `/etc/danted.conf` with scrolling
- **Live Logs** — Tails `journalctl -u danted` with follow mode and auto-refresh
- **Service Status** — Real-time green/red indicator showing if `danted` is running, stopped, or failed
- **Dark Theme TUI** — Clean, readable interface with colored accents and popup dialogs

---

## Prerequisites

- Ubuntu 20.04+ / Debian 11+ (or any systemd-based Linux)
- [`dante-server`](https://pkgs.org/search/?q=dante-server) installed and configured
- Run as **root** (or `sudo`) — required for system user management

---

## Quick Install (One Command)

```bash
bash <(curl -Ls https://raw.githubusercontent.com/theany-org/socks-cli/main/install.sh)
```

This will install Rust (if needed), clone the repo, build the binary, and place it at `/usr/local/bin/socks-cli`.

Then just run:

```bash
sudo socks-cli
```

---

## Manual Install

### 1. Install Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

### 2. Clone & Build

```bash
git clone https://github.com/theany-org/socks-cli.git
cd socks-cli
cargo build --release
```

### 3. Install the Binary

```bash
sudo cp target/release/socks-cli /usr/local/bin/
sudo chmod +x /usr/local/bin/socks-cli
```

### 4. Run

```bash
sudo socks-cli
```

---

## Keyboard Shortcuts

### Global

| Key                 | Action              |
| ------------------- | ------------------- |
| `Tab` / `Shift+Tab` | Switch tabs         |
| `1` `2` `3` `4`     | Jump to tab         |
| `r`                 | Refresh current tab |
| `q` / `Ctrl+C`      | Quit                |

### Users Tab

| Key                    | Action                          |
| ---------------------- | ------------------------------- |
| `↑` / `↓` or `k` / `j` | Select user                     |
| `a`                    | Add new user                    |
| `d` or `Delete`        | Delete selected user            |
| `p`                    | Change selected user's password |

### Status Tab

| Key | Action           |
| --- | ---------------- |
| `s` | Start `danted`   |
| `S` | Stop `danted`    |
| `R` | Restart `danted` |

### Config Tab

| Key                    | Action      |
| ---------------------- | ----------- |
| `↑` / `↓` or `k` / `j` | Scroll      |
| `PgUp` / `PgDn`        | Scroll fast |

### Logs Tab

| Key                    | Action                              |
| ---------------------- | ----------------------------------- |
| `↑` / `↓` or `k` / `j` | Scroll                              |
| `PgUp` / `PgDn`        | Scroll fast                         |
| `G`                    | Jump to bottom / enable follow mode |

---

## How User Auth Works

Dante with PAM authentication uses regular Linux system users. Users created by `socks-cli` have:

- **No home directory** (`--no-create-home`)
- **No shell access** (shell set to `/usr/sbin/nologin`)
- Password managed via `chpasswd`

This means proxy users cannot SSH into your server — they can only authenticate through the SOCKS5 proxy.

---

## Testing Your Proxy

After adding a user, test from any machine with `curl`:

```bash
curl -x socks5://username:password@YOUR_SERVER_IP:1080 https://ifconfig.me
curl -x socks5://username:password@YOUR_SERVER_IP:1080 https://ipinfo.io
```

---

## Example Dante Config

A minimal `/etc/danted.conf` with username/password auth:

```
logoutput: syslog
user.privileged: root
user.unprivileged: nobody

internal: 0.0.0.0 port = 1080
external: eth0

clientmethod: none
socksmethod: username

client pass {
    from: 0.0.0.0/0 to: 0.0.0.0/0
    log: connect disconnect
}

socks pass {
    from: 0.0.0.0/0 to: 0.0.0.0/0
    socksmethod: username
    log: connect disconnect
}
```

> Replace `eth0` with your actual network interface (`ip a` to check).

---

## Install Dante Server

If you haven't set up Dante yet:

```bash
sudo apt-get update
sudo apt-get install -y dante-server
```

Edit `/etc/danted.conf` with the example above, then enable the service:

```bash
sudo systemctl enable danted
sudo systemctl start danted
```

---

## Project Structure

```
src/
├── main.rs      — Entry point, event loop, key handling
├── app.rs       — App state, tabs, popup types
├── ui.rs        — All TUI rendering (ratatui)
├── users.rs     — System user management (useradd/userdel/chpasswd)
├── service.rs   — Danted service control (systemctl)
├── config.rs    — Config file reader
└── logs.rs      — Log fetcher (journalctl)
```

---

## License

MIT
