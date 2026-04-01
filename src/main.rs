mod synth;
mod terminal_interface;
use std::thread::sleep;
use std::{io, time::Duration};

use crossterm::event::Event;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::Builder;
use terminal_interface::*;


fn main() -> io::Result<()> {
    println!("     .-.            .-.");
    println!("    /   \\          /   \\");
    println!("   |   _ \\        / _   |");
    println!("   ;  | \\ \\      / / |  ;");
    println!("    \\  \\ \\ \\_.._/ / /  /");
    println!("     '. '.;'    ';,' .'");
    println!("       './ _    _ \\.'");
    println!("       .'  a __ a  '.");
    println!("  '--./ _,   \\/   ,_ \\.--'");
    println!(" ----|   \\   /\\   /   |----");
    println!("  .--'\\   '-'  '-'    /'--.\"");
    println!("      _>.__  -- _.-  `;");
    println!("    .' _     __/     _/");
    println!("   /    '.,:\".-.\\    /:");
    println!("   |      \\.'   `\"\"`'.\\\\");
    println!("    '-,.__/  _   .-.  ;|_");
    println!("    /` `|| _/ `\\/_  \\_|| `\\");
    println!("   |    ||/ \\-./` \\ / ||   |");
    println!("    \\   ||__/__|___|__||  /");
    println!("     \\_ |_Happy Easter_| /");
    println!("jgs .'  \\ =  _= _ = _= /`\\");
    println!("   /     `-;----=--;--'   \\");
    println!("   \\    _.-'        '.    /");
    println!("    `\"\"`              `\"\"`");
    let (event_sender, event_receiver): (Sender<Event>, Receiver<Event>) = channel();
    Builder::new()
        .name("synth_thread".to_string())
        .spawn(move || synth::synth_loop(event_receiver))?;
    event_sending_loop(event_sender)
}

fn event_sending_loop(event_sender: Sender<Event>) -> io::Result<()> {
    let _raw_mode = InputMode::init();
    loop {
        let mut exit_received: bool = false;
        while let Some(event) = poll_event() {
            exit_received = is_exit_signal(&event);
            // Ignore sending failures as crashing here fucks up terminal.
            let _ = event_sender.send(event);
        }
        if exit_received {
            break;
        }

        sleep(Duration::from_millis(100));
    }
    Ok(())
}
