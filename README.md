# 📈 NetGraph: Lightweight Windows Taskbar Speed Monitor

A blazing-fast, ultra-lightweight network monitor for Windows, written entirely in Rust. NetGraph lives directly in your Windows System Tray, providing a live 32x32 pixel graph of your current Upload and Download speeds.

Built to mimic the native feel of Linux panel applets (like Kali or XFCE), but engineered directly for the Windows API.

---

## ✨ Features

* **Zero CPU Overhead:** Built in Rust and strictly rate-limited to update just once per second. It uses ~0% CPU in the background.
* **Native Windows APIs:** Uses the low-level Windows Performance Counters (the exact same data Task Manager uses) for flawless accuracy.
* **Live Taskbar Graph:** Dynamically renders a 32x32 pixel graph in memory every second.
  * 🟢 **Green (Top):** Download Speed
  * 🔵 **Cyan (Bottom):** Upload Speed
* **Smart Unit Formatting:** Hover over the tray icon to see exact speeds auto-formatted into `B/s`, `KB/s`, or `MB/s`.
* **Auto-Startup:** Automatically registers itself in the Windows Registry to silently start in the background every time you turn on your PC.

---

## 🛠️ Build and Installation

### Prerequisites
You will need to have [Rust and Cargo](https://rustup.rs/) installed on your Windows machine.

### Compiling from Source

1. Clone this repository:
```bash
git clone [https://github.com/YOUR-USERNAME/net-graph.git](https://github.com/YOUR-USERNAME/net-graph.git)
cd net-graph
```

2. Build the executable in release mode (for maximum performance and smallest file size):
```bash
cargo build --release
```

3. Run the program:
```bash
cargo run --release
```

*(Note: On its first run, NetGraph will automatically add itself to your Windows `Run` registry key so it boots on startup!)*

---

## 📌 Pinning it to the Taskbar

By default, Windows hides new System Tray icons. To make it constantly visible:
1. Click the `^` (Hidden Icons) arrow on your Windows taskbar.
2. Click and drag the new NetGraph graph icon down onto the visible part of the taskbar next to your clock. 
3. Windows will remember this preference forever.

---

## 💻 Tech Stack & Dependencies

* **Language:** Rust (2021 Edition)
* **[sysinfo](https://crates.io/crates/sysinfo):** For polling native OS network interfaces.
* **[tray-icon](https://crates.io/crates/tray-icon):** For creating the Win32 system tray instance.
* **[image](https://crates.io/crates/image):** For generating the dynamic graph pixels in memory.
* **[winreg](https://crates.io/crates/winreg):** For writing the auto-startup key to the Windows Registry.