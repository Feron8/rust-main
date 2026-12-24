use std::io::{self, Write};
use std::collections::HashMap;
use std::fs;

const FILE_PATH: &str = "notes.txt";

pub fn save_notes(zagolovok: &HashMap<String, String>) {
    let mut file = fs::File::create(FILE_PATH).expect("Failed to write to file");
    for (key, value) in zagolovok.iter() {
        writeln!(file, "{}|{}", key, value).expect("Failed to write to file");
    }
}

pub fn load_notes(zagolovok: &mut HashMap<String, String>, zametki: &mut Vec<String>) {
    let Ok(content) = fs::read_to_string(FILE_PATH) else {
        return;
    };

    for line in content.lines() {
        if let Some((head, note)) = line.split_once('|') {
            zametki.push(format!("{}: {}", head, note));
            zagolovok.insert(head.to_string(), note.to_string());
        }
    }
}

pub fn clear_console() {
    clearscreen::clear().ok();
}

pub fn add_note(zametki: &mut Vec<String>)
{
    println!("Enter your note: \n");
    let mut note: String = String::new();
    io::stdin().read_line(&mut note).expect("Failed to read line");
    note = note.trim().to_string();
    if note.is_empty() {
        return;
    }
    zametki.push(note);
}
pub fn delete_note(zametki: &mut Vec<String>,  xernia: &mut String) 
{
    println!("Delete last note?(dont insert anything) OR enter the number of the note to delete: ");
                let mut note_index: String = String::new();
                io::stdin().read_line(&mut note_index).expect("Failed to read line");
                if note_index.trim().is_empty() {
                    zametki.pop();
                } else if let Ok(note_index_int) = note_index.trim().parse::<i32>() 
                { if note_index_int > 0 && note_index_int <= zametki.len() as i32 {
                    zametki.remove((note_index_int as usize) - 1);
                } else {
                    println!("Invalid note number.");
                    io::stdin().read_line(xernia).expect("Failed to read line");
                }
            }
}
pub fn hashmap_zametki(zagolovok: &mut HashMap<String, String>, zametki: &mut Vec<String>, xernia: &mut String)
{
    println!("Enter a heading for your note: ");
    let mut head: String = String::new();
    io::stdin().read_line(&mut head).expect("Failed to read line");
    head = head.trim().to_string();

    let mut flag: bool = false;
    for (key, _) in zagolovok.iter() 
    {
        if key == &head 
        {
            flag = true;
            break;
        }
    }
    if flag 
    {
        println!("Heading already exists. Note not added.");
        io::stdin().read_line(xernia).expect("Failed to read line");
    } 
    else 
    {
        println!("Enter your note: ");
        let mut note: String = String::new();
        io::stdin().read_line(&mut note).expect("Failed to read line");
        note = note.trim().to_string();

        zametki.push(format!("{}: {}", head, note));
        zagolovok.insert(head, note);
    }
}