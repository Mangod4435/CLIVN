use std::{ io::{ self, Write }, thread::sleep, time::Duration };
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
				Self::type_text(self, i, chara)?;
			}
		}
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

		for i in text_slcd {
			if let Some(delay) = i.strip_prefix('%') {
				if let Ok(delay) = delay.parse::<u64>() {
					sleep(Duration::from_millis(delay));
					continue;
				}
			}
			for curr_ch in i.chars() {
				print!("{curr_ch}");
				out.flush()?;
				sleep(Duration::from_millis(DEFAULT_DELAY.into()));
			}
		}
		println!("");
		self.curr_order += 1;
		execute!(out, MoveTo(0, self.curr_order))?;
		Self::wait_til_con()?;
		Ok(())
	}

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
}
