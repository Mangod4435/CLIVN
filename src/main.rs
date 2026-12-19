#![allow(non_upper_case_globals)]
mod dialog;
use crossterm::{
	cursor::MoveTo,
	execute,
	terminal::{ Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen },
};
use std::io::{ Write, stdout };

const john: dialog::Character = dialog::Character::John;
const james: dialog::Character = dialog::Character::James;
const narrator: dialog::Character = dialog::Character::Narrator;

fn main() -> std::io::Result<()> {
	let mut dialog = dialog::Dialog { curr_order: 0 };
	let mut out = stdout();

	execute!(out, EnterAlternateScreen, Clear(ClearType::All), MoveTo(0, 0))?;

	dialog.type_text("Hey,\\%100\\ wake up!", john);
	dialog.type_text("Oh see, they didn't wake...\\%100\\ up", james);
	dialog.type_text("...", narrator);
	dialog.type_text("You opened your eyes slowly", narrator);
	dialog.type_text("You look at both John and James", narrator);
	dialog.type_text("Oh hi there!", james);
	dialog.type_text(
		"We found you out of concious at the edge of this world while we in an adventure",
		john
	);
	dialog.type_text(
		"So we brought you here in our town, \\%500\\ it's kinda small and broke...",
		james
	);

	out.flush()?;
	let _ = execute!(out, LeaveAlternateScreen);
	Ok(())
}
