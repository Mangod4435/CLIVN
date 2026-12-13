use std::io::Write;
use std::thread::sleep;
use std::time::Duration;

pub fn type_text(text: &str) {
	for curr_ch in text.chars() {
		print!("{curr_ch}");
		std::io::stdout().flush().expect("failed to flush stdout");
		sleep(Duration::from_millis(100));
	}
	println!("")
}
