mod dialog;

fn main() {
	let mut dialog = dialog::Dialog { curr_order: 0 };
	dialog.type_text("Greetings! \\%500\\newbie.", 0, dialog::Character::Narrator);
	dialog.type_text("You must have been confused with this language, \\%500\\don't you?", 1000, dialog::Character::Narrator);
}
