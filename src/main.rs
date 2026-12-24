mod func;
use std::collections::HashMap;
use std::io;

fn main() 
{
    let mut zagolovok: HashMap<String, String> = HashMap::new();
    let mut zametki: Vec<String> = Vec::new();
    func::load_notes(&mut zametki);
    if zametki.is_empty() {
        zametki.push(String::from("Hello, world!"));
    }
    loop
    {
        println!("\n Zametki Menu: \n 1. Add a note \n 2. Delete note \n 3. View notes \n 4. Add a Heading with a Note \n 5. Exit\n");
        let mut nomer: String = String::new();
        let mut xernia: String = String::new();
        io::stdin().read_line(&mut nomer).expect("Failed to read line");
        let nomer_int = nomer.trim().parse::<i32>().expect("Please type a number!");
        match nomer_int {
            1=> {
                func::add_note(&mut zametki);
                func::save_notes(&zametki);
                func::clear_console();
                }
            2=> {
                func::delete_note(&mut zametki,  &mut xernia);
                func::save_notes(&zametki);
                func::clear_console();
                }
            3=> {
                func::clear_console();
                println!("\nYour notes:");
                for i in 0..zametki.len() {
                    println!("{}. \t", zametki[i]);
                }
                io::stdin().read_line(&mut xernia).expect("Failed to read line");
                func::clear_console();
            }
            4=> {
                func::hashmap_zametki(&mut zagolovok, &mut zametki, &mut xernia);
                func::save_notes(&zametki);
                func::clear_console();
            }
            5=> {
                func::clear_console();
                println!("Exiting...");
                break;
            }
            _=> println!("Invalid option."),
        }

    }
}