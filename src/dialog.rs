use std::{ io::{ self, Write }, time::{ Duration, Instant } };
use crossterm::{
	cursor::{ MoveTo },
	event::{ self, Event, KeyCode, KeyEventKind },
	execute,
	terminal::{ disable_raw_mode, enable_raw_mode },
};

use crate::TEXT;
const DEFAULT_DELAY: u16 = 50;

#[derive(Clone, Copy)]
pub enum Character {
	John,
	James,
	Narrator,
}

impl Character {
	fn as_str(&self) -> &str {
		match self {
			Character::John => "John",
			Character::James => "James",
			Character::Narrator => "",
		}
	}
}

#[derive(Default)]
pub struct Dialog {
	pub(crate) curr_order: u16,
}

impl Dialog {
	pub fn from_main_dialog(&mut self) -> io::Result<()> {
		enable_raw_mode()?;
		// Turn literal "\x1b" in dialog.txt into real ESC bytes for ANSI styling
		let text: String = TEXT.replace(['\n', '\r'], "").replace("\\x1b", "\x1b");
		let text: Vec<&str> = text.split("\\\\").collect();
		let mut chara: Character = Character::Narrator;
		for i in text {
			if i.starts_with(":") {
				let i_s = &i[1..];
				match i_s {
					"john" => {
						chara = Character::John;
					}
					"james" => {
						chara = Character::James;
					}
					"narrator" => {
						chara = Character::Narrator;
					}
					_ => {}
				}
			} else {
				Self::type_text(self, i, chara)?;
			}
		}
		disable_raw_mode()?;
		Ok(())
	}

	pub fn type_text(&mut self, text: &str, chara: Character) -> io::Result<()> {
		let mut out = std::io::stdout();
		let chara_tx = chara.as_str();
		let text_slcd: Vec<&str> = text.split("\\").collect();

		let _ = execute!(out, MoveTo(0, self.curr_order));
		if chara_tx.is_empty() {
			print!(" * ");
		} else {
			print!("{chara_tx} * ");
		}
		out.flush()?;

		'text: for (seg_index, i) in text_slcd.iter().enumerate() {
			if let Some(delay) = i.strip_prefix('%') {
				if let Ok(delay) = delay.parse::<u64>() {
					if Self::wait_or_skip(Duration::from_millis(delay))? {
						Self::print_remaining(&text_slcd[seg_index + 1..], &mut out)?;
						break 'text;
					}
					continue;
				}
			}
			let chars: Vec<char> = i.chars().collect();
			let mut in_escape = false;
			for (idx, curr_ch) in chars.iter().enumerate() {
				print!("{curr_ch}");
				out.flush()?;
				// Print ANSI escape sequences instantly, no typing delay
				if *curr_ch == '\x1b' {
					in_escape = true;
					continue;
				}
				if in_escape {
					if curr_ch.is_ascii_alphabetic() {
						in_escape = false;
					}
					continue;
				}
				if Self::wait_or_skip(Duration::from_millis(DEFAULT_DELAY.into()))? {
					let rest: String = chars[idx + 1..].iter().collect();
					print!("{rest}");
					Self::print_remaining(&text_slcd[seg_index + 1..], &mut out)?;
					break 'text;
				}
			}
		}
		println!("");
		self.curr_order += 1;
		execute!(out, MoveTo(0, self.curr_order))?;
		Self::wait_til_con()?;
		Ok(())
	}

	/// Waits for `dur`, returning `true` early if the player presses Enter/Z.
	fn wait_or_skip(dur: Duration) -> io::Result<bool> {
		let start = Instant::now();
		loop {
			let Some(left) = dur.checked_sub(start.elapsed()) else {
				return Ok(false);
			};
			if event::poll(left)? {
				match event::read()? {
					Event::Key(key)
						if key.kind == KeyEventKind::Press &&
							matches!(key.code, KeyCode::Enter | KeyCode::Char('z' | 'Z')) =>
					{
						return Ok(true);
					}
					_ => {}
				}
			}
		}
	}

	/// Prints all remaining segments of a line instantly, skipping pause markers.
	fn print_remaining(segments: &[&str], out: &mut io::Stdout) -> io::Result<()> {
		for seg in segments {
			if let Some(delay) = seg.strip_prefix('%') {
				if delay.parse::<u64>().is_ok() {
					continue;
				}
			}
			print!("{seg}");
		}
		out.flush()
	}

	fn wait_til_con() -> io::Result<()> {
		loop {
			match event::read()? {
				Event::Key(key) if key.kind == KeyEventKind::Press => {
					if
						matches!(key.code, KeyCode::Enter) ||
						matches!(key.code, KeyCode::Char('z' | 'Z'))
					{
						break Ok(());
					}
				}
				_ => {}
			}
		}
	}
}
