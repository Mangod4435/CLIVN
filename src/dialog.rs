use std::io::Write;
use std::thread::sleep;
use std::time::Duration;

pub fn type_text(text: &str) {
	print!(" * ");
	flush();
	for curr_ch in text.chars() {
		print!("{curr_ch}");
		flush();
		sleep(Duration::from_millis(100));
	}
	println!("")
}

#[allow(unused)]
pub fn type_text_with_no_aste(text: &str) {
	for curr_ch in text.chars() {
		print!("{curr_ch}");
		std::io::stdout().flush().expect("failed to flush stdout");
		sleep(Duration::from_millis(100));
	}
	println!("")
}

fn flush() {
	std::io::stdout().flush().expect("falied to flush stdout");
}
