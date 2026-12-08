#![forbid(unsafe_code)]
use keyboard_navigation::*;

fn main() {
    let file = std::fs::read_to_string("/etc/default/keyboard")
        .map(|t| parse_keyboard_conf(&t))
        .unwrap_or_default();
    let live = std::process::Command::new("setxkbmap")
        .arg("-query")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| parse_setxkbmap(&String::from_utf8_lossy(&o.stdout)));
    let eff = effective(&file, live.as_ref());
    println!("model: {}", eff.model);
    println!("layout: {}", eff.layout.join(","));
    println!("variant: {}", eff.variant.join(","));
    println!("options: {}", eff.options.join(","));
    for f in findings(&eff) {
        println!("note: {f}");
    }
}
