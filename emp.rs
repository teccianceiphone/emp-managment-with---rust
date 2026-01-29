use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Write};

#[derive(Serialize, Deserialize, Debug)]
struct Employee {
    id: String,
    name: String,
    role: String,
    salary: f64,
}

const FILE_NAME: &str = "employees.json";

fn load_employees() -> Vec<Employee> {
    if let Ok(data) = fs::read_to_string(FILE_NAME) {
        serde_json::from_str(&data).unwrap_or(Vec::new())
    } else {
        Vec::new()
    }
}

fn save_employees(employees: &Vec<Employee>) {
    let data = serde_json::to_string_pretty(employees).unwrap();
    fs::write(FILE_NAME, data).unwrap();
}

fn input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();

    let mut buf = String::new();
    io::stdin().read_line(&mut buf).unwrap();
    buf.trim().to_string()
}

fn add_employee(employees: &mut Vec<Employee>) {
    let emp = Employee {
        id: input("ID: "),
        name: input("Name: "),
        role: input("Role: "),
        salary: input("Salary: ").parse().unwrap(),
    };

    employees.push(emp);
    save_employees(employees);
    println!("✅ Employee Added");
}

fn view_employees(employees: &Vec<Employee>) {
    if employees.is_empty() {
        println!("No employees found.");
        return;
    }

    for e in employees {
        println!(
            "{} | {} | {} | ₹{:.2}",
            e.id, e.name, e.role, e.salary
        );
    }
}

fn search_employee(employees: &Vec<Employee>) {
    let id = input("Enter ID: ");
    for e in employees {
        if e.id == id {
            println!("{:?}", e);
            return;
        }
    }
    println!("❌ Employee Not Found");
}

fn update_employee(employees: &mut Vec<Employee>) {
    let id = input("Enter ID to Update: ");

    for e in employees.iter_mut() {
        if e.id == id {
            e.name = input("New Name: ");
            e.role = input("New Role: ");
            e.salary = input("New Salary: ").parse().unwrap();

            save_employees(employees);
            println!("🔁 Employee Updated");
            return;
        }
    }
    println!("❌ Employee Not Found");
}

fn delete_employee(employees: &mut Vec<Employee>) {
    let id = input("Enter ID to Delete: ");
    let len_before = employees.len();

    employees.retain(|e| e.id != id);

    if employees.len() < len_before {
        save_employees(employees);
        println!("🗑️ Employee Deleted");
    } else {
        println!("❌ Employee Not Found");
    }
}

fn main() {
    let mut employees = load_employees();

    loop {
        println!("\n--- Employee Management System (Rust) ---");
        println!("1. Add Employee");
        println!("2. View Employees");
        println!("3. Search Employee");
        println!("4. Update Employee");
        println!("5. Delete Employee");
        println!("6. Exit");

        match input("Choose: ").as_str() {
            "1" => add_employee(&mut employees),
            "2" => view_employees(&employees),
            "3" => search_employee(&employees),
            "4" => update_employee(&mut employees),
            "5" => delete_employee(&mut employees),
            "6" => {
                println!("👋 Bye brother!");
                break;
            }
            _ => println!("Invalid choice!"),
        }
    }
}
