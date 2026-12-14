use std::io::Write;
use std::thread::sleep;
use std::time::Duration;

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
			std::io::stdout().flush().expect("failed to flush stdout");
			sleep(Duration::from_millis(100));
		}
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
