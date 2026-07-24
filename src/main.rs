#![windows_subsystem = "windows"]

use image::{Rgba, RgbaImage};
use std::collections::VecDeque;
use std::env;
use std::time::{Duration, Instant};
use sysinfo::Networks;
use tray_icon::{Icon, TrayIconBuilder};
use winreg::enums::*;
use winreg::RegKey;
use winit::event_loop::{ControlFlow, EventLoop};

fn main() {
    // 1. Tell Windows to run this program on startup automatically
    register_startup();

    let mut networks = Networks::new_with_refreshed_list();
    
    let mut history: VecDeque<(f64, f64)> = VecDeque::with_capacity(32);
    for _ in 0..32 {
        history.push_back((0.0, 0.0));
    }

    let event_loop = EventLoop::new().unwrap();

    let initial_icon = generate_icon(&history);
    let mut tray_icon = TrayIconBuilder::new()
        .with_tooltip("Calculating network speeds...")
        .with_icon(initial_icon)
        .build()
        .unwrap();

    let mut last_update = Instant::now();
    let mut prev_dl_total: u64 = 0;
    let mut prev_ul_total: u64 = 0;

    event_loop.run(move |_event, elwt| {
        elwt.set_control_flow(ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(200)));

        let elapsed = last_update.elapsed();
        if elapsed >= Duration::from_secs(1) {
            networks.refresh_list(); 
            networks.refresh();
            
            let mut current_dl_total: u64 = 0;
            let mut current_ul_total: u64 = 0;

            for (_name, data) in &networks {
                current_dl_total += data.total_received();
                current_ul_total += data.total_transmitted();
            }

            let dl_delta = if prev_dl_total > 0 && current_dl_total >= prev_dl_total {
                current_dl_total - prev_dl_total
            } else { 0 };

            let ul_delta = if prev_ul_total > 0 && current_ul_total >= prev_ul_total {
                current_ul_total - prev_ul_total
            } else { 0 };

            let seconds_passed = elapsed.as_secs_f64();
            let dl_speed_bytes = dl_delta as f64 / seconds_passed;
            let ul_speed_bytes = ul_delta as f64 / seconds_passed;

            prev_dl_total = current_dl_total;
            prev_ul_total = current_ul_total;
            last_update = Instant::now();

            history.pop_front();
            history.push_back((dl_speed_bytes, ul_speed_bytes));

            let new_icon = generate_icon(&history);
            tray_icon.set_icon(Some(new_icon)).unwrap();

            tray_icon
                .set_tooltip(Some(format!(
                    "DL: {}\nUL: {}",
                    format_speed(dl_speed_bytes),
                    format_speed(ul_speed_bytes)
                )))
                .unwrap();
        }
    }).unwrap();
}

/// Automatically adds this executable to the Windows Startup Registry
fn register_startup() {
    if let Ok(exe_path) = env::current_exe() {
        if let Some(path_str) = exe_path.to_str() {
            let hkcu = RegKey::predef(HKEY_CURRENT_USER);
            if let Ok(path) = hkcu.open_subkey_with_flags(
                "Software\\Microsoft\\Windows\\CurrentVersion\\Run",
                KEY_SET_VALUE,
            ) {
                // This registers the app as "NetGraph" in the startup list
                let _ = path.set_value("NetGraph", &path_str);
            }
        }
    }
}

fn format_speed(bytes_per_sec: f64) -> String {
    if bytes_per_sec >= 1_048_576.0 {
        format!("{:.2} MB/s", bytes_per_sec / 1_048_576.0)
    } else if bytes_per_sec >= 1024.0 {
        format!("{:.1} KB/s", bytes_per_sec / 1024.0)
    } else {
        format!("{:.0} B/s", bytes_per_sec)
    }
}

fn generate_icon(history: &VecDeque<(f64, f64)>) -> Icon {
    let width = 32;
    let height = 32;
    let mut img = RgbaImage::new(width, height);

    let min_scale_bytes = 102_400.0; 
    let max_dl = history.iter().map(|(dl, _)| *dl).fold(min_scale_bytes, f64::max);
    let max_ul = history.iter().map(|(_, ul)| *ul).fold(min_scale_bytes, f64::max);

    for x in 0..width {
        for y in 0..height {
            img.put_pixel(x, y, Rgba([30, 30, 30, 255]));
        }
    }

    for (x, &(dl, ul)) in history.iter().enumerate() {
        let dl_height = ((dl / max_dl) * 15.0) as u32; 
        let ul_height = ((ul / max_ul) * 15.0) as u32;

        for y in (16 - dl_height)..16 {
            img.put_pixel(x as u32, y, Rgba([0, 255, 128, 255])); 
        }
        for y in 16..(16 + ul_height) {
            img.put_pixel(x as u32, y, Rgba([0, 192, 255, 255])); 
        }
    }

    let (w, h) = img.dimensions();
    let rgba = img.into_raw();
    Icon::from_rgba(rgba, w, h).unwrap()
}