// Import necessary modules for input/output and file handling
use std::io::{self, Write};
use std::fs;
// Serialization crates (need to add to Cargo.toml)
use serde::{Serialize, Deserialize};

// File name where bills will be saved
const DB_FILE: &str = "bills.json";

// A struct to represent a single bill
// Derive traits: Debug (for printing), Clone (for copying), 
// Serialize and Deserialize (for saving/loading JSON)
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Bill {
    name: String,
    amount: f64,
}

// The main program loop
fn main() {
    // Load existing bills from file (or start empty)
    let mut bills = load_bills();

    loop {
        show_menu();
        let choice = get_input("Choose an option: ");

        // Match user input to menu options
        match choice.as_str() {
            "1" => add_bill(&mut bills),
            "2" => view_bills(&bills),
            "3" => remove_bill(&mut bills),
            "4" => edit_bill(&mut bills),
            "5" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid choice, please try again."),
        }
    }
}

// Display the menu
fn show_menu() {
    println!("\n===== Bill Manager =====");
    println!("1. Add a bill");
    println!("2. View all bills");
    println!("3. Remove a bill");
    println!("4. Edit a bill");
    println!("5. Exit");
    println!("======================");
}

// Helper to read user input (returns trimmed String)
fn get_input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();  // Make sure prompt appears immediately
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");
    input.trim().to_string()
}

// Load bills from JSON file (if exists)
fn load_bills() -> Vec<Bill> {
    // Try to read the file contents
    match fs::read_to_string(DB_FILE) {
        Ok(data) => {
            // If file exists, parse JSON into Vec<Bill>
            // If parsing fails, start with empty vector
            serde_json::from_str(&data).unwrap_or_else(|_| {
                println!("Warning: Failed to parse bills file, starting fresh.");
                Vec::new()
            })
        }
        Err(_) => Vec::new(), // File doesn't exist yet – start empty
    }
}

// Save bills to JSON file
fn save_bills(bills: &Vec<Bill>) {
    // Convert Vec<Bill> to pretty-printed JSON string
    
    let data = serde_json::to_string_pretty(bills).expect("Failed to serialize bills");
    fs::write(DB_FILE, data).expect("Failed to write to file");
}

// Stage 1: Add a bill
fn add_bill(bills: &mut Vec<Bill>) {
    let name = get_input("Bill name: ");
    let amount_str = get_input("Amount owed: ");
    
    // Parse amount string to f64, handle error
    let amount: f64 = match amount_str.parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Invalid amount, please enter a number.");
            return;
        }
    };
    
    let bill = Bill { name, amount };
    bills.push(bill);
    save_bills(bills);  // Save to file after adding
    println!("Bill added successfully!");
}

// Stage 1: View existing bills
fn view_bills(bills: &Vec<Bill>) {
    if bills.is_empty() {
        println!("No bills to show.");
        return;
    }
    println!("\n--- Your Bills ---");
    // Iterate with index (starting from 1 for display)
    for (i, bill) in bills.iter().enumerate() {
        println!("{}. {}: Ksh {:.2}", i + 1, bill.name, bill.amount);
    }
    println!("------------------");
}

// Stage 2: Remove a bill
fn remove_bill(bills: &mut Vec<Bill>) {
    view_bills(bills);
    if bills.is_empty() {
        return;
    }
    
    let index_str = get_input("Enter the number of the bill to remove: ");
    let index: usize = match index_str.parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Invalid number.");
            return;
        }
    };
    
    // Validate index (1-based user input)
    if index == 0 || index > bills.len() {
        println!("No bill with that number.");
        return;
    }
    
    // Remove the bill (index -1 because vector is 0-based)
    let removed = bills.remove(index - 1);
    save_bills(bills);  // Save after removal
    println!("Removed: {} - Ksh {:.2}", removed.name, removed.amount);
}

// Stage 3: Edit an existing bill
fn edit_bill(bills: &mut Vec<Bill>) {
    view_bills(bills);
    if bills.is_empty() {
        return;
    }
    
    let index_str = get_input("Enter the number of the bill to edit: ");
    let index: usize = match index_str.parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Invalid number.");
            return;
        }
    };
    
    if index == 0 || index > bills.len() {
        println!("No bill with that number.");
        return;
    }

    // Get mutable reference to the selected bill
    let bill = &mut bills[index - 1];
    println!("Editing bill: {} (Ksh {:.2})", bill.name, bill.amount);
    println!("Leave blank to keep current value.");

    // Edit name if user provides new one
    let new_name = get_input("New name: ");
    if !new_name.is_empty() {
        bill.name = new_name;
    }

    // Edit amount if user provides new one
    let new_amount_str = get_input("New amount: ");
    if !new_amount_str.is_empty() {
        match new_amount_str.parse() {
            Ok(num) => bill.amount = num,
            Err(_) => println!("Invalid amount, keeping original."),
        }
    }
    
    save_bills(bills);  // Save after editing
    println!("Bill updated successfully!");
}