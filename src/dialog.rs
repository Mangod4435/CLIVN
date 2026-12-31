use std::{ io::{ self, Write }, time::{ Duration, Instant } };
use crossterm::{
	cursor::MoveTo,
	event::{ self, Event, KeyCode, KeyEventKind },
	execute,
	terminal::{ Clear, ClearType, disable_raw_mode, enable_raw_mode, size },
};

use crate::{ TEXT };
const DEFAULT_DELAY: u16 = 50;

const CHAPS: &str =
	r#"
   ________                __               
  / ____/ /_  ____ _____  / /____  _____    
 / /   / __ \/ __ `/ __ \/ __/ _ \/ ___/    
/ /___/ / / / /_/ / /_/ / /_/  __/ /        
\____/_/ /_/\__,_/ .___/\__/\___/_/         
                /_/                         
"#;
const ZERO: &str = r#"
   ____ 
  / __ \
 / / / /
/ /_/ / 
\____/  
        
"#;
const ONE: &str = r#"
   ___
  <  /
  / / 
 / /  
/_/   
      
"#;
const TWO: &str = r#"
   ___ 
  |__ \
  __/ /
 / __/ 
/____/ 
       
"#;
const THREE: &str = r#"
   _____
  |__  /
   /_ < 
 ___/ / 
/____/  
        
"#;
const FOUR: &str = r#"
   __ __
  / // /
 / // /_
/__  __/
  /_/   
        
"#;
const FIVE: &str = r#"
    ______
   / ____/
  /___ \  
 ____/ /  
/_____/   
          "#;
const SIX: &str = r#"
   _____
  / ___/
 / __ \ 
/ /_/ / 
\____/  
        
"#;
const SEVEN: &str = r#"
 _____
/__  /
  / / 
 / /  
/_/   
      
"#;
const EIGHT: &str = r#"
   ____ 
  ( __ )
 / __  |
/ /_/ / 
\____/  
        
"#;
const NINE: &str = r#"
   ____ 
  / __ \
 / /_/ /
 \__, / 
/____/  
        
"#;

#[derive(Clone, Copy)]
pub enum Character {
	John,
	James,
	Narrator,
	Priest,
}

impl Character {
	fn as_str(&self) -> &str {
		match self {
			Character::John => "John",
			Character::James => "James",
			Character::Priest => "priest",
			_ => "",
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
					"priest" => {
						chara = Character::Priest;
					}
					_ => {}
				}
			} else if i.starts_with("^") {
				let num: String = i[1..].chars().collect();
				if let Ok(chapter) = num.parse::<u16>() {
					self.display_chapter(chapter)?;
				}
			} else {
				Self::type_text(self, i, chara)?;
			}
		}
		disable_raw_mode()?;
		Ok(())
	}

	/// Shows a centered chapter title screen built from ASCII art, then waits for the player.
	/// Positions the cursor with MoveTo so each line starts at the same centered column.
	fn display_chapter(&mut self, chapter: u16) -> io::Result<()> {
		let mut out = std::io::stdout();
		let (cols, rows) = size().unwrap_or((80, 24));

		let pairs = Self::chapter_lines(chapter);
		let banner_w = pairs
			.iter()
			.map(|[b, _]| b.len())
			.max()
			.unwrap_or(0) as u16;
		let digit_w = pairs
			.iter()
			.map(|[_, d]| d.len())
			.max()
			.unwrap_or(0) as u16;
		let gap: u16 = if digit_w > 0 { 2 } else { 0 };
		let total_w = banner_w + gap + digit_w;
		let x = cols.saturating_sub(total_w) / 2;
		let block_h = pairs.len() as u16;
		let y0 = rows.saturating_sub(block_h) / 2;

		execute!(out, Clear(ClearType::All))?;
		for (i, [banner, digit]) in pairs.iter().enumerate() {
			let y = y0 + (i as u16);
			execute!(out, MoveTo(x, y))?;
			write!(out, "{}", banner)?;
			if !digit.is_empty() {
				execute!(out, MoveTo(x + banner_w + gap, y))?;
				write!(out, "{}", digit)?;
			}
		}
		out.flush()?;

		self.curr_order = 0;
		Self::wait_til_con()?;
		Ok(())
	}

	/// Builds the chapter title as pairs: [banner line, digit line].
	/// The caller positions the cursor so the banner sits left and the digit sits
	/// to the right of it on the same row (array thing).
	fn chapter_lines(chapter: u16) -> Vec<[String; 2]> {
		let chap: Vec<&str> = CHAPS.lines().skip(1).collect();
		let digits: Vec<&str> = chapter.to_string().chars().map(Self::digit_art).collect();
		let dig_lines: Vec<Vec<&str>> = digits
			.iter()
			.map(|d| d.lines().skip(1).collect())
			.collect();

		(0..chap.len())
			.map(|i| {
				let banner = chap[i].trim_end().to_string();
				let mut digit = String::new();
				for d in &dig_lines {
					if let Some(dl) = d.get(i) {
						let t = dl.trim_end();
						if !t.is_empty() {
							if !digit.is_empty() {
								digit.push(' ');
							}
							digit.push_str(t);
						}
					}
				}
				[banner, digit]
			})
			.collect()
	}

	fn digit_art(d: char) -> &'static str {
		match d {
			'0' => ZERO,
			'1' => ONE,
			'2' => TWO,
			'3' => THREE,
			'4' => FOUR,
			'5' => FIVE,
			'6' => SIX,
			'7' => SEVEN,
			'8' => EIGHT,
			'9' => NINE,
			_ => ZERO,
		}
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
					Event::Key(key) if
						key.kind == KeyEventKind::Press &&
						matches!(key.code, KeyCode::Enter | KeyCode::Char('z' | 'Z'))
					=> {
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
