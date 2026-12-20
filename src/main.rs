#![allow(non_upper_case_globals)]
mod dialog;
use crossterm::{
	cursor::MoveTo,
	execute,
	terminal::{ Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen },
};
use std::io::{ Write, stdout };

const TEXT: &str = include_str!("../assets/dialog.txt");

fn main() -> std::io::Result<()> {
	let mut dialog = dialog::Dialog { curr_order: 0 };
	let mut out = stdout();

	execute!(out, EnterAlternateScreen, Clear(ClearType::All), MoveTo(0, 0))?;

	dialog.from_main_dialog();

	out.flush()?;
	let _ = execute!(out, LeaveAlternateScreen);
	Ok(())
}
