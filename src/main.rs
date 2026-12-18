mod dialog;

fn main() {
	dialog::Dialog::type_text("Greetings! \\%500\\newbie.", 0);
	dialog::Dialog::type_text("You must have been confused with this language, \\%500\\don't you?", 1000);
}
