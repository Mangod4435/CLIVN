use std::io::{ self, Write };
use std::thread::sleep;
use std::time::Duration;
use crossterm::cursor::{ MoveTo };
use crossterm::event::{ self, Event, KeyCode, KeyEventKind };
use crossterm::execute;
use crossterm::terminal::{ disable_raw_mode, enable_raw_mode };

use crate::TEXT;

const DEFAULT_DELAY: u16 = 50;

#[derive(Clone, Copy)]
pub enum Character {
	John,
	James,
	Narrator,
}

impl Character {
	fn as_str(&self) -> &'static str {
		match self {
			Character::John => "John",
			Character::James => "James",
			Character::Narrator => "",
		}
	}
}

pub struct Dialog {
	pub(crate) curr_order: u16,
}

impl Dialog {
	#[allow(unused)]
	pub fn from_main_dialog(&mut self) {
		let text: String = TEXT.replace(['\n', '\r'], "");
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
				Self::type_text(self, i, chara);
			}
		}
	}
	pub fn type_text(&mut self, text: &str, chara: Character) {
		let mut out = std::io::stdout();
		let chara_tx = chara.as_str();
		let text_slcd: Vec<&str> = text.split("\\").collect();

		let _ = execute!(out, MoveTo(0, self.curr_order));
		if chara_tx.is_empty() {
			print!(" * ");
		} else {
			print!("{chara_tx} * ");
		}
		Self::flush();

		for i in text_slcd {
			if let Some(delay) = i.strip_prefix('%') {
				if let Ok(delay) = delay.parse::<u64>() {
					sleep(Duration::from_millis(delay));
					continue;
				}
			}
			for curr_ch in i.chars() {
				print!("{curr_ch}");
				Self::flush();
				sleep(Duration::from_millis(DEFAULT_DELAY.into()));
			}
		}
		println!("");
		self.curr_order += 1;
		let _ = execute!(out, MoveTo(0, self.curr_order));
		let _ = Self::wait_til_con();
	}

	#[allow(unused)]
	pub fn type_text_with_no_aste(text: &str, slp_bfr_aste: u64) {
		let text_slcd: Vec<&str> = text.split("\\").collect();
		sleep(Duration::from_millis(slp_bfr_aste));
		for i in text_slcd {
			if let Some(delay) = i.strip_prefix('%') {
				if let Ok(delay) = delay.parse::<u64>() {
					sleep(Duration::from_millis(delay));
					continue;
				}
			}
			for curr_ch in i.chars() {
				print!("{curr_ch}");
				Self::flush();
				sleep(Duration::from_millis(DEFAULT_DELAY.into()));
			}
		}
		println!("")
	}

	#[allow(unused)]
	fn wait_til_con() -> io::Result<()> {
		enable_raw_mode()?;

		let result: io::Result<()> = loop {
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
		};

		let restore_result = disable_raw_mode();
		result?;
		restore_result
	}

	fn flush() {
		std::io::stdout().flush().expect("falied to flush stdout");
	}
}
