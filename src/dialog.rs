use std::io::Write;
use std::thread::sleep;
use std::time::Duration;

const DEFAULT_DELAY: u16 = 50;

fn parse(text: &str) -> Vec<&str> {
	text.split("\\").collect()
}

pub fn type_text(text: &str) {
	#[allow(unused)]
	let text_slcd = parse(text);
	print!(" * ");
	flush();
	for i in text_slcd {
		if let Some(delay) = i.strip_prefix('%') {
			if let Ok(delay) = delay.parse::<u64>() {
				sleep(Duration::from_millis(delay));
				continue;
			}
		}
		for curr_ch in i.chars() {
			print!("{curr_ch}");
			flush();
			sleep(Duration::from_millis(DEFAULT_DELAY.into()));
		}
	}
}

#[allow(unused)]
pub fn type_text_with_no_aste(text: &str) {
	for curr_ch in text.chars() {
		print!("{curr_ch}");
		flush();
		sleep(Duration::from_millis(DEFAULT_DELAY.into()));
	}
	println!("")
}

fn flush() {
	std::io::stdout().flush().expect("falied to flush stdout");
}
