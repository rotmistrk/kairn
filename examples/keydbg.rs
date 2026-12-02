// Quick key debugger — run with: cargo run --example keydbg
use crossterm::{event, terminal};
use std::io::Write;

fn main() {
    terminal::enable_raw_mode().unwrap();
    println!("Press keys (Ctrl-C to quit):\r");
    loop {
        if event::poll(std::time::Duration::from_millis(100)).unwrap() {
            if let event::Event::Key(k) = event::read().unwrap() {
                print!("  {:?}\r\n", k);
                std::io::stdout().flush().unwrap();
                if k.code == event::KeyCode::Char('c') && k.modifiers.contains(event::KeyModifiers::CONTROL) {
                    break;
                }
            }
        }
    }
    terminal::disable_raw_mode().unwrap();
}
