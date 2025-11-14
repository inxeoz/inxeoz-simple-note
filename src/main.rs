use std::{
    fs,
    io::{self, Read, Write},
    path::PathBuf,
};
use clap::{Arg, ArgAction, Command};

/// Path to the notes directory
fn notes_dir() -> PathBuf {
    let mut dir = dirs::home_dir().expect("HOME not found");
    dir.push(".config/inxeoz_notes");
    fs::create_dir_all(&dir).expect("Cannot create notes directory");
    dir
}

/// Returns (sorted notes, next_num)
fn load_notes() -> (Vec<(usize, PathBuf)>, usize) {
    let mut notes = Vec::new();
    let dir = notes_dir();

    for entry in fs::read_dir(&dir).unwrap() {
        if let Ok(entry) = entry {
            if let Some(name) = entry.file_name().to_str() {
                if let Ok(num) = name.parse::<usize>() {
                    notes.push((num, entry.path()));
                }
            }
        }
    }

    notes.sort_by_key(|(n, _)| *n);

    let next = notes.last().map(|(n, _)| n + 1).unwrap_or(1);

    (notes, next)
}

/// Add a new note (can be non-interactive if text is passed)
fn add_note(note_text: Option<String>) {
    let content = match note_text {
        Some(text) => text,
        None => {
            println!("📝 Type your note. Press Ctrl+D when done:\n");

            let mut content = String::new();
            io::stdin().read_to_string(&mut content).unwrap();
            content
        }
    };

    if content.trim().is_empty() {
        println!("⚠️ Empty note — nothing saved.");
        return;
    }

    let (_, next_num) = load_notes();

    let mut path = notes_dir();
    path.push(next_num.to_string());

    if fs::write(&path, content).is_ok() {
        println!("✅ Saved as note #{}.", next_num);
    } else {
        println!("❌ Failed to save note.");
    }
}

/// List all notes (first line preview)
fn list_notes() {
    let (notes, _) = load_notes();

    if notes.is_empty() {
        println!("📘 No notes yet.");
        return;
    }

    println!("\n📘 Your Notes:\n");

    for (num, path) in notes {
        let content = fs::read_to_string(path).unwrap_or_default();
        let first = content.lines().next().unwrap_or("(empty)");
        println!("[{}] {}", num, first);
    }

    println!();
}

/// Delete a note
fn delete_note(note_num: &str) {
    let mut path = notes_dir();
    path.push(note_num);

    match fs::remove_file(&path) {
        Ok(_) => println!("🗑️ Deleted note #{}.", note_num),
        Err(_) => println!("❌ Note #{} not found.", note_num),
    }
}

/// Show a note (display the full content)
fn show_note(note_num: &str) {
    let mut path = notes_dir();
    path.push(note_num);

    match fs::read_to_string(&path) {
        Ok(content) => println!("\n📖 Note #{}:\n\n{}", note_num, content),
        Err(_) => println!("❌ Note #{} not found.", note_num),
    }
}

fn main() {
    let matches = Command::new("Inxeoz Notes")
        .version("0.1.0")
        .author("Your Name")
        .about("A minimalist note manager")
        .arg(
            Arg::new("add")
                .long("add")
                .action(ArgAction::SetTrue)
                .help("Add a new note. You can provide text directly as an argument."),
        )
        .arg(
            Arg::new("del")
                .long("del")
                .value_name("NOTE_NUM")
                .help("Delete an existing note")
                .num_args(1),
        )
        .arg(
            Arg::new("list")
                .long("list")
                .action(ArgAction::SetTrue)
                .help("List all notes"),
        )
        .arg(
            Arg::new("show")
                .long("show")
                .value_name("NOTE_NUM")
                .help("Display full content of a note")
                .num_args(1),
        )
        .arg(
            Arg::new("text")
                .long("text")
                .value_name("TEXT")
                .help("Text for the new note. Only used with --add.")
                .num_args(1),
        )
        .get_matches();

    if matches.get_flag("add") {
        let note_text = matches.get_one::<String>("text").cloned();
        add_note(note_text);
    } else if let Some(note_num) = matches.get_one::<String>("del") {
        delete_note(note_num);
    } else if matches.get_flag("list") {
        list_notes();
    } else if let Some(note_num) = matches.get_one::<String>("show") {
        show_note(note_num);
    } else {
        println!("Invalid option. Use --help for usage details.");
    }
}
