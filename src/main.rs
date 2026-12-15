mod dialog;
use std::{ thread::sleep, time::Duration };

fn main() {
	dialog::type_text("Greetings! \\%500\\newbie.");
	sleep(Duration::from_millis(1000));
	dialog::type_text("You must have been confused with this language\\%500\\, don't you?");
}
