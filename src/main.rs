use std::io;

fn hex_to_rgb(hex: &str) -> Option<(u8,u8, u8)> {

    let hex = hex.trim_start_matches('#');

    if hex.len() != 6 {
        return None;
    }

    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;

    Some((r,g,b))
}


fn main() {
    println!("Enter the hex color:");   
    let mut hex = String::new();

    io::stdin().read_line(&mut hex).expect("Failed to read");

    let hex = hex.as_str().trim();

    match hex_to_rgb(hex) {
        Some((r,g,b)) => println!("RGB({},{},{})", r,g,b),
        None => println!("Invalid hex")
    }


}
