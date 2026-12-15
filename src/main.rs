use accessibility_platform::*;
use std::process::Command;

fn main() {
    let bins = probe_binaries();
    let found = bins.iter().filter(|(_, ok)| *ok).count();
    println!("a11y binaries: {found}/{}", bins.len());
    for (n, ok) in &bins {
        println!("  {} {}", if *ok { "+" } else { "-" }, n);
    }
    println!("at-spi bus launcher running: {}", atspi_running());
    let g = Command::new("gsettings")
        .args([
            "get",
            "org.gnome.desktop.a11y.interface",
            "toolkit-accessibility",
        ])
        .output();
    let tk = g
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .and_then(|s| parse_bool(&s))
        .unwrap_or(false);
    println!("toolkit-accessibility: {tk}");
    println!("{}", assess(atspi_running(), tk, found));
}
