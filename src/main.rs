mod dialog;
use std::io::{ self, Read };

fn main() -> io::Result<()> {
	dialog::type_text("Greetings! \\%500\\newbie.");
	io::stdin().read(&mut [0])?;
	dialog::type_text("You must have been confused with this language\\%500\\, don't you?");
	println!();
	Ok(())
}
