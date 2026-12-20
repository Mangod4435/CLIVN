mod dialog;
use crossterm::{
	cursor::MoveTo,
	execute,
	terminal::{ Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen },
};
use std::io::stdout;

const TEXT: &str = include_str!("../assets/dialog.txt");

fn main() -> std::io::Result<()> {
	let mut dialog = dialog::Dialog::default();
	let mut out = stdout();

	execute!(out, EnterAlternateScreen, Clear(ClearType::All), MoveTo(0, 0))?;
	dialog.from_main_dialog()?;
	execute!(out, LeaveAlternateScreen)?;
	Ok(())
}
