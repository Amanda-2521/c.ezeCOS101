use std::fs;
use std::io;

fn admin() {
    println!("{}", fs::read_to_string("globacom_dbase.sql").unwrap());
}

fn project_manager() {
    println!("{}", fs::read_to_string("project_tb.sql").unwrap());
}

fn employee() {
    println!("{}", fs::read_to_string("staff_tb.sql").unwrap());
}

fn customer() {
    println!("{}", fs::read_to_string("customer_tb.sql").unwrap());
}

fn vendor() {
    println!("{}", fs::read_to_string("dataplan_tb.sql").unwrap());
}

fn main() {
    println!("Select role: 1. Admin | 2. Project Manager | 3. Employee | 4. Customer | 5. Vendor");

    let mut choice = String::new();
    io::stdin().read_line(&mut choice).unwrap();

    match choice.trim() {
        "1" => admin(),
        "2" => project_manager(),
        "3" => employee(),
        "4" => customer(),
        "5" => vendor(),
        _ => println!("Invalid choice"),
    }
}

